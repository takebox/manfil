use std::borrow::Cow;

use anyhow::Result;
use manfil_config::MANFIL;
use manfil_core::{Ctx, mgr::MgrSnap};
use manfil_fs::splatter::Splatter;
use manfil_macro::succ;
use manfil_parser::mgr::ShellForm;
use manfil_proxy::TasksProxy;
use manfil_scheduler::process::ShellOpt;
use manfil_shared::data::Data;
use manfil_widgets::input::InputEvent;

use crate::{Actor, act, input};

pub struct Shell;

impl Actor for Shell {
	type Form = ShellForm;

	const NAME: &str = "shell";

	fn act(cx: &mut Ctx, mut form: Self::Form) -> Result<Data> {
		act!(mgr:escape_visual, cx)?;

		let cwd = form.cwd.take().unwrap_or_else(|| cx.cwd().to_owned());
		let snap = MgrSnap::from(&cx.mgr);

		let input = if form.interactive {
			Some(input!(
				cx,
				MANFIL.input.shell(form.block).with_value(&*form.run).with_cursor(form.cursor)
			)?)
		} else {
			None
		};

		tokio::spawn(async move {
			if let Some(mut rx) = input {
				match rx.recv().await {
					Some(InputEvent::Submit(e)) => form.run = Cow::Owned(e),
					_ => return Ok(()),
				}
			}
			if form.run.is_empty() {
				return Ok(());
			}

			TasksProxy::process_open(ShellOpt {
				cwd,
				cmd: Splatter::new(snap).splat(&*form.run)?,
				block: form.block,
				orphan: form.orphan,
			});
			anyhow::Ok(())
		});

		succ!();
	}
}
