use std::mem;

use anyhow::Result;
use manfil_core::Ctx;
use manfil_macro::{render, succ};
use manfil_parser::cmp::ShowForm;
use manfil_shared::data::Data;

use crate::Actor;

pub struct Show;

impl Actor for Show {
	type Form = ShowForm;

	const NAME: &str = "show";

	fn act(cx: &mut Ctx, Self::Form { opt }: Self::Form) -> Result<Data> {
		let cmp = &mut cx.cmp;
		if cmp.ticket != opt.ticket {
			succ!();
		}

		if !cmp.refresh(opt) {
			succ!(render!(mem::take(&mut cmp.visible)));
		}

		cmp.offset = 0;
		cmp.cursor = 0;
		cmp.visible = true;
		succ!(render!());
	}
}
