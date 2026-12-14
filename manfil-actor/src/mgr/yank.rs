use anyhow::Result;
use manfil_core::{Ctx, mgr::Yanked};
use manfil_macro::render;
use manfil_parser::mgr::YankForm;
use manfil_shared::data::Data;

use crate::{Actor, act};

pub struct Yank;

impl Actor for Yank {
	type Form = YankForm;

	const NAME: &str = "yank";

	fn act(cx: &mut Ctx, form: Self::Form) -> Result<Data> {
		act!(mgr:escape_visual, cx)?;

		cx.mgr.yanked =
			Yanked::new(form.cut, cx.tab().selected_or_hovered_files().map(Into::into).collect());
		render!(cx.mgr.yanked.catchup_revision(true));

		act!(mgr:escape_select, cx)
	}
}
