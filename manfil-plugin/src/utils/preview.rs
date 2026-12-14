use mlua::{ExternalError, FromLua, Function, IntoLuaMulti, Lua, Table, Value};
use manfil_binding::elements::Area;
use manfil_core::{Highlighter, MgrProxy, tab::PreviewLock};
use manfil_fs::file::FileRef;
use manfil_runner::previewer::PeekError;
use manfil_shared::scope::ScopeLike;
use manfil_shim::fs::Error;
use manfil_widgets::Renderable;

use super::Utils;

impl Utils {
	// TODO:
	// return (Text?, PeekError?) instead of (String, usize?) to align with other
	// APIs, and allow users to use the Text for more flexible preview
	pub(super) fn preview_code(lua: &Lua) -> mlua::Result<Function> {
		lua.create_async_function(|lua, t: Table| async move {
			let area: Area = t.raw_get("area")?;
			let path = t.raw_get::<FileRef>("file")?.borrow(|f| Ok(f.content_path().into_owned()))?;
			let mut lock = PreviewLock::try_from(t)?;

			let inner = match Highlighter::oneshot(path, lock.skip, area.size(), lock.to_scope()).await {
				Ok(text) => text,
				Err(e @ PeekError::Exceeded(max)) => return (e, max).into_lua_multi(&lua),
				Err(e) => return e.into_lua_multi(&lua),
			};

			lock.data = vec![Renderable::Text(inner.into()).with_area(area)];

			MgrProxy::update_peeked(lock);
			().into_lua_multi(&lua)
		})
	}

	pub(super) fn preview_widget(lua: &Lua) -> mlua::Result<Function> {
		lua.create_async_function(|lua, (t, value): (Table, Value)| async move {
			let mut lock = PreviewLock::try_from(t)?;

			lock.data = match value {
				Value::Nil => vec![],
				Value::Table(_) => Vec::from_lua(value, &lua)?,
				Value::UserData(ud) => match Renderable::try_from(&ud) {
					Ok(r) => vec![r],
					Err(e) => {
						let err = ud.take::<Error>().map_err(|_| e)?;
						vec![
							Renderable::Clear(Default::default()).with_area(lock.area),
							Renderable::from(err).with_area(lock.area),
						]
					}
				},
				_ => Err("preview widget must be a renderable element or a table of them".into_lua_err())?,
			};

			MgrProxy::update_peeked(lock);
			Ok(())
		})
	}
}
