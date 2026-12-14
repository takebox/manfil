use std::borrow::Cow;

use anyhow::Result;
use manfil_config::MANFIL;
use manfil_core::Ctx;
use manfil_macro::{render, succ};
use manfil_parser::mgr::TabRenameForm;
use manfil_proxy::MgrProxy;
use manfil_shared::{data::Data, scope::ScopeLike};
use manfil_widgets::input::InputEvent;

use crate::{Actor, act, input};

pub struct TabRename;

impl Actor for TabRename {
	type Form = TabRenameForm;

	const NAME: &str = "tab_rename";

	fn act(cx: &mut Ctx, form: Self::Form) -> Result<Data> {
		if !form.interactive {
			cx.tab_mut().pref.name = form.name.unwrap_or_default().into_owned();
			act!(app:title, cx).ok();
			succ!(render!());
		}

		let scope = cx.tab().to_scope();
		let mut input = input!(
			cx,
			MANFIL.input.tab_rename().with_value(form.name.unwrap_or(Cow::Borrowed(&cx.tab().pref.name)))
		)?;

		tokio::spawn(async move {
			if let Some(InputEvent::Submit(name)) = input.recv().await {
				MgrProxy::tab_rename(scope, name);
			}
		});
		succ!();
	}
}
