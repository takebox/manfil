use anyhow::Result;
use manfil_core::Ctx;
use manfil_macro::succ;
use manfil_parser::spot::CopyForm;
use manfil_shared::data::Data;
use manfil_widgets::CLIPBOARD;

use crate::Actor;

pub struct Copy;

impl Actor for Copy {
	type Form = CopyForm;

	const NAME: &str = "copy";

	fn act(cx: &mut Ctx, form: Self::Form) -> Result<Data> {
		let Some(lock) = &cx.spot().lock else { succ!() };
		let Some(table) = lock.table() else { succ!() };

		let mut s = String::new();
		match form.r#type.as_ref() {
			"cell" => {
				let Some(cell) = table.selected_cell() else { succ!() };
				s = cell.to_string();
			}
			"line" => {
				// TODO
			}
			_ => {}
		}

		futures::executor::block_on(CLIPBOARD.set(s));
		succ!();
	}
}
