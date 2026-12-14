use anyhow::Result;
use manfil_binding::runtime_scope;
use manfil_core::Ctx;
use manfil_macro::succ;
use manfil_parser::app::LuaForm;
use manfil_plugin::LUA;
use manfil_shared::data::Data;

use crate::{Actor, lives::Lives};

pub struct Lua;

impl Actor for Lua {
	type Form = LuaForm;

	const NAME: &str = "lua";

	fn act(cx: &mut Ctx, form: Self::Form) -> Result<Data> {
		let chunk = LUA.load(&*form.code).set_name("anonymous");

		let result: mlua::Result<Data> =
			Lives::scope(cx, |cx| runtime_scope!(cx, "inline", chunk.eval()));

		succ!(result?);
	}
}
