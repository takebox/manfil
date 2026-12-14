#[cfg(unix)]
use mlua::{Function, Lua};
#[cfg(unix)]
use manfil_shared::strand::StrandBuf;

use super::Utils;

impl Utils {
	#[cfg(unix)]
	pub(super) fn uid(lua: &Lua) -> mlua::Result<Function> {
		lua.create_function(|_, ()| Ok(manfil_shim::Uzers::uid()))
	}

	#[cfg(unix)]
	pub(super) fn gid(lua: &Lua) -> mlua::Result<Function> {
		lua.create_function(|_, ()| Ok(manfil_shim::Uzers::gid()))
	}

	#[cfg(unix)]
	pub(super) fn user_name(lua: &Lua) -> mlua::Result<Function> {
		lua.create_function(|_, uid: Option<u32>| {
			Ok(manfil_shim::Uzers::user_name(uid).map(StrandBuf::from))
		})
	}

	#[cfg(unix)]
	pub(super) fn group_name(lua: &Lua) -> mlua::Result<Function> {
		lua.create_function(|_, gid: Option<u32>| {
			Ok(manfil_shim::Uzers::group_name(gid).map(StrandBuf::from))
		})
	}

	#[cfg(unix)]
	pub(super) fn host_name(lua: &Lua) -> mlua::Result<Function> {
		lua.create_function(|lua, ()| manfil_shared::hostname().map(|s| lua.create_string(s)).transpose())
	}
}
