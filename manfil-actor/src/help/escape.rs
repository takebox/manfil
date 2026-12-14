use anyhow::Result;
use manfil_core::Ctx;
use manfil_macro::{render, succ};
use manfil_parser::VoidForm;
use manfil_shared::data::Data;
use manfil_widgets::input::InputMode;

use crate::{Actor, act};

pub struct Escape;

impl Actor for Escape {
	type Form = VoidForm;

	const NAME: &str = "escape";

	fn act(cx: &mut Ctx, _: Self::Form) -> Result<Data> {
		if cx.help.input.mode() == InputMode::Normal {
			return act!(help:close, cx);
		}

		act!(escape, cx.help.input)?;
		succ!(render!());
	}
}
