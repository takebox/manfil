use anyhow::Result;
use manfil_macro::{render, succ};
use manfil_shared::data::Data;

use crate::input::{Input, InputMode, op::InputOp, parser::InsertOpt};

impl Input {
	pub(crate) fn insert(&mut self, opt: InsertOpt) -> Result<Data> {
		let snap = self.snap_mut();
		if snap.mode == InputMode::Normal {
			snap.op = InputOp::None;
			snap.mode = InputMode::Insert;
		} else {
			succ!();
		}

		if opt.append {
			act!(r#move, self, 1)?;
		}

		succ!(render!());
	}
}
