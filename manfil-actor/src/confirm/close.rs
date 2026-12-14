use anyhow::Result;
use manfil_core::Ctx;
use manfil_macro::{render, succ};
use manfil_parser::confirm::CloseForm;
use manfil_shared::data::Data;

use crate::Actor;

pub struct Close;

impl Actor for Close {
	type Form = CloseForm;

	const NAME: &str = "close";

	fn act(cx: &mut Ctx, form: Self::Form) -> Result<Data> {
		cx.confirm.token.complete(form.submit);
		cx.confirm.visible = false;
		succ!(render!());
	}
}
