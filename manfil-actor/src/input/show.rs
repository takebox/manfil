use std::ops::DerefMut;

use anyhow::Result;
use manfil_config::{THEME, MANFIL};
use manfil_core::Ctx;
use manfil_macro::{render, succ};
use manfil_parser::input::ShowForm;
use manfil_shared::data::Data;
use manfil_shim::teli::Padable;

use crate::{Actor, act};

pub struct Show;

impl Actor for Show {
	type Form = ShowForm;

	const NAME: &str = "show";

	fn act(cx: &mut Ctx, Self::Form { mut opt }: Self::Form) -> Result<Data> {
		act!(input:close, cx)?;

		let area = cx.mgr.area(opt.position).padding(cx.input.padding());
		let input = &mut cx.input;
		input.main.name = opt.name.clone();
		input.main.title = opt.title.clone();
		input.main.position = opt.position;
		input.main.visible = true;

		opt.styles = (&THEME.input).into();
		opt.blinking = MANFIL.input.cursor_blink;
		*input.main.deref_mut() = manfil_widgets::input::Input::new(opt)?;
		input.main.repos(area);

		succ!(render!());
	}
}
