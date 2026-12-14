use anyhow::Result;
use manfil_core::Ctx;
use manfil_macro::succ;
use manfil_parser::VoidForm;
use manfil_shared::data::Data;

use crate::Actor;

pub struct Dismiss;

impl Actor for Dismiss {
	type Form = VoidForm;

	const NAME: &str = "dismiss";

	fn act(cx: &mut Ctx, _: Self::Form) -> Result<Data> {
		succ!(cx.which.dismiss(None));
	}
}
