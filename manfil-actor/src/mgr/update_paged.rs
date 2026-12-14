use anyhow::Result;
use manfil_core::Ctx;
use manfil_macro::succ;
use manfil_parser::mgr::UpdatePagedForm;
use manfil_shared::data::Data;

use crate::Actor;

pub struct UpdatePaged;

impl Actor for UpdatePaged {
	type Form = UpdatePagedForm;

	const NAME: &str = "update_paged";

	fn act(cx: &mut Ctx, form: Self::Form) -> Result<Data> {
		if form.only_if.is_some_and(|u| u != cx.cwd()) {
			succ!();
		}

		let targets = cx.current().paginate(form.page.unwrap_or(cx.current().page));
		if !targets.is_empty() {
			cx.tasks.fetch_paged(cx.tab(), targets, &cx.mgr.mimetype);
			cx.tasks.preload_paged(cx.tab(), targets, &cx.mgr.mimetype);
		}
		succ!();
	}
}
