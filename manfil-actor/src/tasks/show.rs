use anyhow::Result;
use manfil_core::Ctx;
use manfil_macro::{render, succ};
use manfil_parser::VoidForm;
use manfil_shared::data::Data;

use crate::{Actor, act};

pub struct Show;

impl Actor for Show {
	type Form = VoidForm;

	const NAME: &str = "show";

	fn act(cx: &mut Ctx, _: Self::Form) -> Result<Data> {
		let tasks = &mut cx.tasks;
		if tasks.visible {
			succ!();
		}

		tasks.visible = true;
		tasks.snaps = tasks.paginate();

		act!(tasks:arrow, cx)?;
		succ!(render!());
	}
}
