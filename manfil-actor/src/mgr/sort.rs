use anyhow::Result;
use manfil_core::Ctx;
use manfil_macro::succ;
use manfil_parser::{mgr::SortForm, spark::SparkKind};
use manfil_shared::{Source, data::Data};

use crate::{Actor, act, mgr::Checkpoint};

pub struct Sort;

impl Actor for Sort {
	type Form = SortForm;

	const NAME: &str = "sort";

	fn act(cx: &mut Ctx, form: Self::Form) -> Result<Data> {
		let pref = &mut cx.tab_mut().pref;
		pref.sorter = form.apply(pref.sorter);

		if cx.level == 1 {
			act!(mgr:sync, Checkpoint::new(cx))?;
		}

		succ!()
	}

	fn hook(cx: &Ctx, _: &Self::Form) -> Option<SparkKind> {
		match cx.source() {
			Source::Ind => Some(SparkKind::IndSort),
			Source::Key => Some(SparkKind::KeySort),
			_ => None,
		}
	}
}
