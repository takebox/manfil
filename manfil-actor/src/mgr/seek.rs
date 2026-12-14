use anyhow::Result;
use manfil_config::MANFIL;
use manfil_core::Ctx;
use manfil_macro::{relay, succ};
use manfil_parser::mgr::SeekForm;
use manfil_runner::previewer::SeekJob;
use manfil_shared::data::Data;

use crate::{Actor, act};

pub struct Seek;

impl Actor for Seek {
	type Form = SeekForm;

	const NAME: &str = "seek";

	fn act(cx: &mut Ctx, form: Self::Form) -> Result<Data> {
		let Some(hovered) = cx.hovered() else {
			succ!(cx.preview_mut().reset());
		};

		let Some(mime) = cx.mgr.mimetype.get(&hovered.url) else {
			succ!(cx.preview_mut().reset());
		};

		let Some(previewer) = MANFIL.plugin.previewers.matches(hovered, mime) else {
			succ!(cx.preview_mut().reset());
		};

		// Cancel the previous preview job if any
		cx.preview().scope.cancel();

		let job = SeekJob {
			file:  hovered.clone(),
			mime:  mime.to_owned().into(),
			units: form.units,
			scope: cx.scope.clone(),
		};

		let action =
			relay!(app:plugin, [&previewer.name]).with_scope(&job).with(1, job).with("method", "seek");

		act!(app:plugin, cx.nested(&action)?, action)
	}
}
