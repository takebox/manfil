use anyhow::Result;
use manfil_core::Ctx;
use manfil_macro::succ;
use manfil_parser::tasks::OutputForm;
use manfil_shared::data::Data;

use crate::Actor;

pub struct Output;

impl Actor for Output {
	type Form = OutputForm;

	const NAME: &str = "output";

	fn act(cx: &mut Ctx, form: Self::Form) -> Result<Data> {
		cx.tasks.scheduler.custom_output(form.id, form.out);
		succ!()
	}
}
