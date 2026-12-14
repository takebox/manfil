use anyhow::Result;
use manfil_core::{Ctx, mgr::CdSource};
use manfil_macro::succ;
use manfil_parser::VoidForm;
use manfil_shared::data::Data;
use manfil_shim::OptionExt;

use crate::{Actor, act};

pub struct Forward;

impl Actor for Forward {
	type Form = VoidForm;

	const NAME: &str = "forward";

	fn act(cx: &mut Ctx, _: Self::Form) -> Result<Data> {
		if let Some(u) = cx.tab_mut().backstack.shift_forward().owned() {
			act!(mgr:cd, cx, (u, CdSource::Forward))?;
		}
		succ!()
	}
}
