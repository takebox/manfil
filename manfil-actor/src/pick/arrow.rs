use anyhow::Result;
use manfil_core::Ctx;
use manfil_macro::{render, succ};
use manfil_parser::ArrowForm;
use manfil_shared::data::Data;
use manfil_widgets::Scrollable;

use crate::Actor;

pub struct Arrow;

impl Actor for Arrow {
	type Form = ArrowForm;

	const NAME: &str = "arrow";

	fn act(cx: &mut Ctx, form: Self::Form) -> Result<Data> {
		succ!(render!(cx.pick.scroll(form.step)));
	}
}
