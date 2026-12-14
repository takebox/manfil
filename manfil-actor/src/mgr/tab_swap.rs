use anyhow::Result;
use manfil_core::Ctx;
use manfil_dds::Pubsub;
use manfil_macro::{log_if_err, render, succ};
use manfil_parser::ArrowForm;
use manfil_shared::data::Data;

use crate::Actor;

pub struct TabSwap;

impl Actor for TabSwap {
	type Form = ArrowForm;

	const NAME: &str = "tab_swap";

	fn act(cx: &mut Ctx, form: Self::Form) -> Result<Data> {
		let tabs = cx.tabs_mut();

		let new = form.step.add(tabs.cursor, tabs.len(), 0, 0, 0);
		if new == tabs.cursor {
			succ!();
		}

		tabs.items.swap(tabs.cursor, new);
		tabs.cursor = new;

		log_if_err!(Pubsub::pub_after_tab(cx.active().id));
		succ!(render!());
	}
}
