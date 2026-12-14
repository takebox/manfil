use anyhow::Result;
use manfil_core::Ctx;
use manfil_macro::succ;
use manfil_parser::tasks::ProcessOpenForm;
use manfil_shared::data::Data;

use crate::Actor;

pub struct ProcessOpen;

impl Actor for ProcessOpen {
	type Form = ProcessOpenForm;

	const NAME: &str = "process_open";

	fn act(cx: &mut Ctx, form: Self::Form) -> Result<Data> {
		let done = cx.tasks.scheduler.process_open(form.opt);

		if let Some(replier) = form.replier {
			tokio::spawn(async move {
				replier.send(Ok(done.future().await.into())).ok();
			});
		}

		succ!();
	}
}
