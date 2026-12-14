use anyhow::Result;
use mlua::{ObjectLike, Table};
use manfil_actor::lives::Lives;
use manfil_binding::runtime_scope;
use manfil_core::Ctx;
use manfil_macro::{log_if_err, succ};
use manfil_parser::app::DndForm;
use manfil_plugin::LUA;
use manfil_shared::data::Data;

use crate::Actor;

pub struct Dnd;

impl Actor for Dnd {
	type Form = DndForm;

	const NAME: &str = "dnd";

	fn act(cx: &mut Ctx, form: Self::Form) -> Result<Data> {
		let Some(size) = cx.term.as_ref().and_then(|t| t.size().ok()) else { succ!() };
		let area = manfil_binding::elements::Rect::from(size);

		let result = Lives::scope(cx, move |cx| {
			runtime_scope!(cx, "root", {
				let root = LUA.globals().raw_get::<Table>("Root")?.call_method::<Table>("new", area)?;

				root.call_method::<()>(if form.event.is_drag() { "drag" } else { "drop" }, form.event)
			})
		});

		log_if_err!("Drag-and-drop event handler", &result);
		succ!(result?);
	}
}
