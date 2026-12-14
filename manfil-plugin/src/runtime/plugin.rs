use mlua::{IntoLua, Lua, Value};
use manfil_binding::{Composer, ComposerGet};
use manfil_config::MANFIL;

pub(super) fn plugin() -> Composer<ComposerGet> {
	fn get(lua: &Lua, key: &[u8]) -> mlua::Result<Value> {
		match key {
			b"fetchers" => MANFIL.plugin.fetchers.into_lua(lua),
			b"spotters" => MANFIL.plugin.spotters.into_lua(lua),
			b"preloaders" => MANFIL.plugin.preloaders.into_lua(lua),
			b"previewers" => MANFIL.plugin.previewers.into_lua(lua),
			_ => Ok(Value::Nil),
		}
	}

	Composer::new(get)
}
