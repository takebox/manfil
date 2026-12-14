use anyhow::Result;
use manfil_core::Ctx;
use manfil_macro::{render, succ};
use manfil_parser::VoidForm;
use manfil_shared::data::Data;

use crate::{Actor, act};

pub struct Unyank;

impl Actor for Unyank {
	type Form = VoidForm;

	const NAME: &str = "unyank";

	fn act(cx: &mut Ctx, _: Self::Form) -> Result<Data> {
		let repeek = cx.hovered().is_some_and(|f| f.is_dir() && cx.mgr.yanked.contains_in(&f.url));
		cx.mgr.yanked.clear();

		render!(cx.mgr.yanked.catchup_revision(false));
		if repeek {
			act!(mgr:peek, cx, true)?;
		}

		succ!();
	}
}
