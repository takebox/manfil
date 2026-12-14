use anyhow::Result;
use manfil_core::Ctx;
use manfil_macro::succ;
use manfil_parser::VoidForm;
use manfil_shared::data::Data;

use crate::Actor;

pub struct Close;

impl Actor for Close {
	type Form = VoidForm;

	const NAME: &str = "close";

	fn act(cx: &mut Ctx, _: Self::Form) -> Result<Data> {
		succ!(cx.spot_mut().reset());
	}
}
