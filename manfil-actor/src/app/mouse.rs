use anyhow::Result;
use mlua::{ObjectLike, Table};
use manfil_actor::lives::Lives;
use manfil_binding::runtime_scope;
use manfil_core::Ctx;
use manfil_macro::{log_if_err, succ};
use manfil_parser::app::MouseForm;
use manfil_plugin::LUA;
use manfil_shared::data::Data;
use manfil_term::event::MouseEventKind;

use crate::Actor;

pub struct Mouse;

impl Actor for Mouse {
	type Form = MouseForm;

	const NAME: &str = "mouse";

	fn act(cx: &mut Ctx, form: Self::Form) -> Result<Data> {
		let Some(size) = cx.term.as_ref().and_then(|t| t.size().ok()) else { succ!() };
		let area = manfil_binding::elements::Rect::from(size);

		let result = Lives::scope(cx, move |cx| {
			runtime_scope!(cx, "root", {
				let root = LUA.globals().raw_get::<Table>("Root")?.call_method::<Table>("new", area)?;

				match form.event.kind {
					MouseEventKind::Down(_) => root.call_method("click", (form.event, false))?,
					MouseEventKind::Up(_) => root.call_method("click", (form.event, true))?,

					MouseEventKind::ScrollDown => root.call_method("scroll", (form.event, 1))?,
					MouseEventKind::ScrollUp => root.call_method("scroll", (form.event, -1))?,

					MouseEventKind::ScrollRight => root.call_method("touch", (form.event, 1))?,
					MouseEventKind::ScrollLeft => root.call_method("touch", (form.event, -1))?,

					MouseEventKind::Moved => root.call_method("move", form.event)?,
					MouseEventKind::Drag(_) => root.call_method("drag", form.event)?,
				}

				Ok(())
			})
		});

		log_if_err!("Mouse event handler", &result);
		succ!(result?);
	}
}
