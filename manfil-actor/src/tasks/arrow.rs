use anyhow::Result;
use manfil_core::{Ctx, tasks::Tasks};
use manfil_macro::{render, succ};
use manfil_parser::ArrowForm;
use manfil_shared::data::Data;

use crate::Actor;

pub struct Arrow;

impl Actor for Arrow {
	type Form = ArrowForm;

	const NAME: &str = "arrow";

	fn act(cx: &mut Ctx, form: Self::Form) -> Result<Data> {
		let tasks = &mut cx.tasks;

		let old = tasks.cursor;
		tasks.cursor = form.step.add(tasks.cursor, tasks.snaps.len(), Tasks::limit(), 0, 0);

		succ!(render!(tasks.cursor != old));
	}
}
