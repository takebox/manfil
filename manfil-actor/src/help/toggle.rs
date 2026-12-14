use anyhow::Result;
use teli_core::layout::Margin;
use manfil_config::popup::Help;
use manfil_core::Ctx;
use manfil_macro::{render, succ};
use manfil_parser::help::ToggleForm;
use manfil_shared::data::Data;
use manfil_widgets::input::Input;

use crate::Actor;

pub struct Toggle;

impl Actor for Toggle {
	type Form = ToggleForm;

	const NAME: &str = "toggle";

	fn act(cx: &mut Ctx, form: Self::Form) -> Result<Data> {
		let position = Help::position();
		let area = cx.mgr.area(position);
		let input_area = area.inner(Margin::new(1, 1));

		let help = &mut cx.help;
		help.visible = true;
		help.layer = form.layer;
		help.position = position;
		help.height = area.height;

		help.input = Input::default();
		help.input.repos(input_area);

		help.keyword.clear();
		help.offset = 0;
		help.cursor = 0;
		help.filter_apply();

		succ!(render!());
	}
}
