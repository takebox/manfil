use anyhow::Result;
use manfil_core::Ctx;
use manfil_macro::{render, succ};
use manfil_parser::mgr::LinemodeForm;
use manfil_shared::data::Data;

use crate::Actor;

pub struct Linemode;

impl Actor for Linemode {
	type Form = LinemodeForm;

	const NAME: &str = "linemode";

	fn act(cx: &mut Ctx, form: Self::Form) -> Result<Data> {
		let tab = cx.tab_mut();

		if form.new != *tab.pref.linemode {
			tab.pref.linemode = form.new.into();
			render!();
		}

		succ!();
	}
}
