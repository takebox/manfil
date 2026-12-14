use anyhow::Result;
use manfil_core::Ctx;
use manfil_macro::{render, succ};
use manfil_parser::VoidForm;
use manfil_shared::data::Data;

use crate::{Actor, act};

pub struct Close;

impl Actor for Close {
	type Form = VoidForm;

	const NAME: &str = "close";

	fn act(cx: &mut Ctx, _: Self::Form) -> Result<Data> {
		let tasks = &mut cx.tasks;
		if !tasks.visible {
			succ!();
		}

		tasks.visible = false;
		tasks.snaps = Vec::new();

		act!(tasks:arrow, cx)?;
		succ!(render!());
	}
}
