use mlua::{IntoLua, Lua};
use manfil_macro::plugin_preset as preset;

fn slim_lua(lua: &Lua) -> mlua::Result<()> {
	// Base
	let globals = lua.globals();
	globals.raw_set("ui", crate::ui::compose())?;
	globals.raw_set("ya", crate::utils::compose())?;
	globals.raw_set("fs", crate::fs::compose())?;
	globals.raw_set("vf", &*manfil_config::VFS)?;
	globals.raw_set("rt", crate::runtime::compose())?;
	globals.raw_set("km", crate::keymap::compose())?;
	globals.raw_set("th", crate::theme::compose().into_lua(lua)?)?;

	manfil_fs::stat::Stat::install(lua)?;
	manfil_fs::file::File::install(lua)?;
	manfil_shared::url::UrlBuf::install(lua)?;
	manfil_shared::path::PathBufDyn::install(lua)?;

	manfil_shim::fs::Error::install(lua)?;
	manfil_binding::process::install(lua)?;
	manfil_runner::loader::install(lua)?;

	// Addons
	lua.load(preset!("ya")).set_name("ya.lua").exec()?;

	Ok(())
}

inventory::submit! {
	manfil_runner::RunnerInventory {
		setup: slim_lua,
	}
}
