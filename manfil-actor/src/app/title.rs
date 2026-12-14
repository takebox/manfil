use anyhow::Result;
use manfil_core::Ctx;
use manfil_macro::{succ, writef};
use manfil_parser::{app::TitleForm, spark::SparkKind};
use manfil_shared::{Source, data::Data};
use manfil_tty::{TTY, sequence::SetTitle};
use manfil_tui::RatermState;

use crate::Actor;

pub struct Title;

impl Actor for Title {
	type Form = TitleForm;

	const NAME: &str = "title";

	fn act(cx: &mut Ctx, form: Self::Form) -> Result<Data> {
		let s = form.value.unwrap_or_else(|| format!("Manfil: {}", cx.active().name()).into());
		writef!(TTY.writer(), "{}", SetTitle(&s))?;

		manfil_tui::STATE.set(RatermState { title: !s.is_empty(), ..manfil_tui::STATE.get() });
		succ!()
	}

	fn hook(cx: &Ctx, _form: &Self::Form) -> Option<SparkKind> {
		match cx.source() {
			Source::Ind => Some(SparkKind::IndAppTitle),
			_ => None,
		}
	}
}
