use anyhow::Result;
use manfil_macro::{render, succ};
use manfil_shared::data::Data;

use crate::input::{Input, InputMode, InputOp};

impl Input {
	pub(crate) fn undo(&mut self, _: ()) -> Result<Data> {
		if self.snap().op != InputOp::None {
			succ!();
		}

		if !self.snaps.undo() {
			succ!();
		}

		act!(r#move, self)?;
		if self.snap().mode == InputMode::Insert {
			act!(escape, self)?;
		}

		succ!(render!());
	}
}
