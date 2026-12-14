use anyhow::Result;
use manfil_core::Ctx;
use manfil_macro::{render, succ};
use manfil_parser::mgr::TabSwitchForm;
use manfil_shared::data::Data;

use crate::{Actor, act, mgr::Checkpoint};

pub struct TabSwitch;

impl Actor for TabSwitch {
	type Form = TabSwitchForm;

	const NAME: &str = "tab_switch";

	fn act(cx: &mut Ctx, form: Self::Form) -> Result<Data> {
		let tabs = cx.tabs();
		let idx = if form.relative {
			form.step.saturating_add_unsigned(tabs.cursor).rem_euclid(tabs.len() as _) as _
		} else {
			form.step as usize
		};

		if idx == tabs.cursor || idx >= tabs.len() {
			succ!();
		}

		let cx = &mut *Checkpoint::new(cx);
		cx.tabs_mut().set_idx(idx);

		let cx = &mut Ctx::renew(cx);
		act!(mgr:hover, cx)?;
		act!(mgr:refresh, cx)?;
		act!(app:title, cx).ok();

		succ!(render!());
	}
}
