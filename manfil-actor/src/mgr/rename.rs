use anyhow::{Result, bail};
use futures::TryFutureExt;
use manfil_config::{MANFIL, popup::ConfirmCfg};
use manfil_core::Ctx;
use manfil_dds::Pubsub;
use manfil_fs::{file::File, op::FilesOp};
use manfil_macro::{log_if_err, ok_or_not_found, succ};
use manfil_parser::mgr::RenameForm;
use manfil_proxy::{ConfirmProxy, MgrProxy};
use manfil_scheduler::NotifyProxy;
use manfil_shared::{data::Data, id::Id, url::{UrlBuf, UrlLike}};
use manfil_vfs::{VfsFile, engine};
use manfil_watcher::WATCHER;
use manfil_widgets::input::InputEvent;

use crate::{Actor, act, input};

pub struct Rename;

impl Actor for Rename {
	type Form = RenameForm;

	const NAME: &str = "rename";

	fn act(cx: &mut Ctx, form: Self::Form) -> Result<Data> {
		act!(mgr:escape_visual, cx)?;

		if !form.hovered && !cx.tab().selected.is_empty() {
			return act!(mgr:bulk_rename, cx);
		}

		let Some(hovered) = cx.hovered() else { succ!() };

		let name = Self::empty_url_part(&hovered.url, &form.empty);
		let cursor = match form.cursor.as_ref() {
			"start" => Some(0),
			"before_ext" => name
				.chars()
				.rev()
				.position(|c| c == '.')
				.filter(|_| hovered.is_file())
				.map(|i| name.chars().count() - i - 1)
				.filter(|&i| i != 0),
			_ => None,
		};

		let (tab, old) = (cx.tab().id, hovered.to_url());
		let mut input =
			input!(cx, MANFIL.input.rename(hovered.is_dir()).with_value(name).with_cursor(cursor))?;

		let fut = async move {
			let Some(InputEvent::Submit(name)) = input.recv().await else { return Ok(()) };
			if name.is_empty() {
				return Ok(());
			}

			let Some(Ok(new)) = old.parent().map(|u| u.try_join(name)) else {
				bail!("Failed to join new name with parent directory");
			};

			if form.force || Self::try_ask(&old, &new).await? {
				Self::r#do(tab, old, new).await?;
			}
			Ok::<(), anyhow::Error>(())
		};

		tokio::spawn(
			fut.unwrap_or_else(|e| NotifyProxy::push_error("Rename failed", format!("{e:#}"))),
		);
		succ!();
	}
}

impl Rename {
	async fn r#do(tab: Id, old: UrlBuf, new: UrlBuf) -> Result<()> {
		let Some((old_t, old_k)) = old.pair() else { return Ok(()) };
		let Some(_) = new.urn().non_empty() else { return Ok(()) };
		let _permit = WATCHER.acquire().await.unwrap();

		let overwritten = engine::casefold(&new).await;
		let mut renamed = engine::rename(&old, &new).await?;

		if let Ok(u) = overwritten
			&& u != new
			&& let Some((trail, key)) = u.pair()
		{
			renamed = ok_or_not_found!(engine::rename(&u, &new).await, renamed);
			FilesOp::Delete(trail.to_owned(), [key.into()].into()).emit();
		}

		renamed = engine::casefold(renamed).await?;
		let Some((new_t, new_k)) = renamed.pair() else { return Ok(()) };

		let file = engine::file(&renamed).await?;
		if new_t == old_t {
			FilesOp::Upsert(old_t.into(), [(old_k.into(), file)].into()).emit();
		} else {
			FilesOp::Delete(old_t.into(), [old_k.into()].into()).emit();
			FilesOp::Upsert(new_t.into(), [(new_k.into(), file)].into()).emit();
		}

		MgrProxy::reveal(&renamed);
		log_if_err!(Pubsub::pub_after_rename(tab, &old, &renamed));
		Ok(())
	}

	async fn try_ask(old: &UrlBuf, new: &UrlBuf) -> Result<bool> {
		let Some(file) = File::maybe_new(&new).await? else {
			return Ok(true);
		};

		Ok(
			engine::same_entry(old, new).await.unwrap_or_default().is_same()
				|| ConfirmProxy::show(ConfirmCfg::overwrite(&file)).await,
		)
	}

	fn empty_url_part(url: &UrlBuf, by: &str) -> String {
		if by == "all" {
			return String::new();
		}

		let ext = url.ext();
		match by {
			"stem" => ext.map_or_else(String::new, |s| format!(".{}", s.display())),
			"ext" if ext.is_some() => format!("{}.", url.stem().unwrap().display()),
			"dot_ext" if ext.is_some() => url.stem().unwrap().to_string_lossy().into_owned(),
			_ => url.name().unwrap_or_default().to_string_lossy().into_owned(),
		}
	}
}
