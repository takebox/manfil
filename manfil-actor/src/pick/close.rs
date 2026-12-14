use anyhow::Result;
use manfil_core::Ctx;
use manfil_macro::{render, succ};
use manfil_parser::pick::CloseForm;
use manfil_shared::data::Data;

use crate::Actor;

pub struct Close;

impl Actor for Close {
	type Form = CloseForm;

	const NAME: &str = "close";

	fn act(cx: &mut Ctx, form: Self::Form) -> Result<Data> {
		let pick = &mut cx.pick;
		if let Some(cb) = pick.callback.take() {
			_ = cb.send(if form.submit { Some(pick.cursor) } else { None });
		}

		pick.cursor = 0;
		pick.offset = 0;
		pick.visible = false;
		succ!(render!());
	}
}
