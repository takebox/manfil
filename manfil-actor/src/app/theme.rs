use anyhow::Result;
use manfil_config::{THEME, build_flavor};
use manfil_core::Ctx;
use manfil_dds::Pubsub;
use manfil_emulator::EMULATOR;
use manfil_macro::{log_if_err, render, succ};
use manfil_parser::VoidForm;
use manfil_scheduler::NotifyProxy;
use manfil_shared::data::Data;
use manfil_shim::serde::Overlay;

use crate::{Actor, act};

pub struct Theme;

impl Actor for Theme {
	type Form = VoidForm;

	const NAME: &str = "theme";

	fn act(cx: &mut Ctx, _: Self::Form) -> Result<Data> {
		match build_flavor(EMULATOR.light().unwrap_or_default()) {
			Ok(theme) => THEME.overlay(theme),
			Err(e) => succ!(NotifyProxy::push_error("Theme load failed", format!("{e:#}"))),
		};

		manfil_plugin::theme::reset()?;
		log_if_err!(Pubsub::pub_after_theme());

		act!(mgr:peek, cx, true)?;
		if cx.spot().visible() {
			act!(mgr:spot, cx, true)?;
		}

		succ!(render!());
	}
}
