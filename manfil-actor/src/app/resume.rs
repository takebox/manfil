use anyhow::Result;
use manfil_core::Ctx;
use manfil_macro::{render, succ};
use manfil_parser::app::ReflowForm;
use manfil_shared::data::Data;
use manfil_tui::Raterm;

use crate::{Actor, act};

pub struct Resume;

impl Actor for Resume {
	type Form = ReflowForm;

	const NAME: &str = "resume";

	fn act(cx: &mut Ctx, form: Self::Form) -> Result<Data> {
		cx.active_mut().preview_mut().reset();

		drop(cx.term.take());
		cx.term = Some(Raterm::start()?);

		// While the app resumes, it's possible that the terminal size has changed.
		// We need to trigger a resize, and render the UI based on the resized area.
		act!(app:resize, cx, form.reflow)?;

		act!(app:title, cx).ok();
		succ!(render!());
	}
}
