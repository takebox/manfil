use anyhow::Result;
use manfil_core::Ctx;
use manfil_macro::succ;
use manfil_parser::mgr::BulkExitForm;
use manfil_shared::data::Data;

use crate::Actor;

pub struct BulkExit;

impl Actor for BulkExit {
	type Form = BulkExitForm;

	const NAME: &str = "bulk_exit";

	fn act(cx: &mut Ctx, form: Self::Form) -> Result<Data> {
		cx.mgr.batcher.decide(form.target, form.accept);
		succ!();
	}
}
