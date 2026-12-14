use anyhow::Result;
use manfil_core::Ctx;
use manfil_macro::succ;
use manfil_parser::mgr::HardlinkForm;
use manfil_shared::data::Data;

use crate::Actor;

pub struct Hardlink;

impl Actor for Hardlink {
	type Form = HardlinkForm;

	const NAME: &str = "hardlink";

	fn act(cx: &mut Ctx, form: Self::Form) -> Result<Data> {
		let mgr = &mut cx.core.mgr;
		let tab = &mgr.tabs[cx.tab];

		if !mgr.yanked.cut {
			cx.core.tasks.file_hardlink(&mgr.yanked, tab.cwd(), form.follow, form.force);
		}

		succ!();
	}
}
