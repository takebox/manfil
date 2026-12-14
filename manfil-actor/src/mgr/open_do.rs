use anyhow::Result;
use hashbrown::HashMap;
use manfil_config::{MANFIL, opener::OpenerRule};
use manfil_core::Ctx;
use manfil_fs::{file::File, files::Files, splatter::Splatter};
use manfil_macro::succ;
use manfil_parser::mgr::OpenDoForm;
use manfil_proxy::{PickProxy, TasksProxy};
use manfil_scheduler::process::ShellOpt;
use manfil_shared::{data::Data, url::UrlBuf};
use manfil_shim::indexmap::IndexSet;

use crate::Actor;

pub struct OpenDo;

impl Actor for OpenDo {
	type Form = OpenDoForm;

	const NAME: &str = "open_do";

	fn act(cx: &mut Ctx, Self::Form { opt }: Self::Form) -> Result<Data> {
		let targets: Vec<_> = opt
			.targets
			.into_iter()
			.map(|file| {
				let mime = cx.mgr.mimetype.get(&file.url).unwrap_or_default();
				(file, mime)
			})
			.filter(|(_, m)| !m.is_empty())
			.collect();

		if targets.is_empty() {
			succ!();
		} else if !opt.interactive {
			succ!(Self::match_and_open(opt.cwd, targets)?);
		}

		let openers: IndexSet<_> = MANFIL.opener.all(MANFIL.open.match_common(&targets)).collect();
		if openers.is_empty() {
			succ!();
		}

		let pick = PickProxy::show(MANFIL.pick.open(openers.iter().map(|o| o.desc()).collect()));
		let files: Files = targets.into_iter().map(|(file, _)| file).collect();
		tokio::spawn(async move {
			if let Some(choice) = pick.await {
				Self::open_with(&openers[choice], &opt.cwd, &files)?;
			}
			anyhow::Ok(())
		});
		succ!();
	}
}

impl OpenDo {
	fn match_and_open(cwd: UrlBuf, targets: Vec<(File, &str)>) -> Result<()> {
		let mut openers: HashMap<_, Files> = Default::default();
		for (file, mime) in targets {
			if let Some(open) = MANFIL.open.matches(&file, mime)
				&& let Some(opener) = MANFIL.opener.first(&open)
			{
				openers.entry(opener).or_default().push(file);
			}
		}
		for (opener, files) in openers {
			Self::open_with(&opener, &cwd, &files)?;
		}
		Ok(())
	}

	fn open_with(opener: &OpenerRule, cwd: &UrlBuf, files: &[File]) -> Result<()> {
		let size = if opener.spread { files.len().max(1) } else { 1 };
		for files in files.chunks(size) {
			TasksProxy::process_open(ShellOpt {
				cwd:    cwd.clone(),
				cmd:    Splatter::new(files).splat(&opener.run)?,
				block:  opener.block,
				orphan: opener.orphan,
			});
		}
		Ok(())
	}
}
