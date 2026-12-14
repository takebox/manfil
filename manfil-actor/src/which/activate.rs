use anyhow::Result;
use manfil_core::{Ctx, which::WhichSorter};
use manfil_macro::{render, succ};
use manfil_parser::{spark::SparkKind, which::ActivateForm};
use manfil_shared::{Source, data::Data};

use crate::Actor;

pub struct Activate;

impl Actor for Activate {
	type Form = ActivateForm;

	const NAME: &str = "activate";

	fn act(cx: &mut Ctx, Self::Form { mut opt }: Self::Form) -> Result<Data> {
		opt.cands.retain(|c| c.on.len() > opt.times);
		WhichSorter::default().sort(&mut opt.cands);

		if opt.cands.is_empty() {
			succ!();
		}

		let which = &mut cx.which;
		which.tx = opt.tx;
		which.layer = opt.layer;
		which.cands = opt.cands;
		which.times = opt.times;

		which.active = true;
		which.silent = opt.silent;
		succ!(render!());
	}

	fn hook(cx: &Ctx, _form: &Self::Form) -> Option<SparkKind> {
		match cx.source() {
			Source::Unknown => Some(SparkKind::IndWhichActivate),
			_ => None,
		}
	}
}
