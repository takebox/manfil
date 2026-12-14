use anyhow::Result;
use manfil_core::Ctx;
use manfil_macro::succ;
use manfil_parser::mgr::PasteForm;
use manfil_shared::data::Data;

use crate::{Actor, act};

pub struct Paste;

impl Actor for Paste {
	type Form = PasteForm;

	const NAME: &str = "paste";

	fn act(cx: &mut Ctx, form: Self::Form) -> Result<Data> {
		let mgr = &mut cx.core.mgr;
		let tab = &mgr.tabs[cx.tab];

		let dest = tab.cwd();
		if mgr.yanked.cut {
			cx.core.tasks.file_move(&mgr.yanked, dest, form.force);

			mgr.tabs.iter_mut().for_each(|t| _ = t.selected.remove_many(mgr.yanked.urls()));
			act!(mgr:unyank, cx)
		} else {
			succ!(cx.core.tasks.file_copy(&mgr.yanked, dest, form.follow, form.force));
		}
	}
}
