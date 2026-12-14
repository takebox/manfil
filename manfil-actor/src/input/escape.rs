use anyhow::Result;
use manfil_core::Ctx;
use manfil_macro::{render, succ};
use manfil_parser::VoidForm;
use manfil_shared::data::Data;
use manfil_widgets::input::InputOp;

use crate::{Actor, act};

pub struct Escape;

impl Actor for Escape {
	type Form = VoidForm;

	const NAME: &str = "escape";

	fn act(cx: &mut Ctx, _: Self::Form) -> Result<Data> {
		use manfil_widgets::input::InputMode as M;
		let Some(mut guard) = cx.input.lock_mut() else {
			succ!();
		};

		let (mode, op) = (guard.snap().mode, guard.snap().op);
		act!(escape, guard)?;

		drop(guard);
		match mode {
			M::Normal if op == InputOp::None => act!(input:close, cx),
			M::Insert => act!(cmp:close, cx),
			M::Normal | M::Replace => Ok(().into()),
		}?;

		succ!(render!());
	}
}
