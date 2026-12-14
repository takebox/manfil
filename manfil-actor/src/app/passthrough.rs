use anyhow::Result;
use manfil_core::Ctx;
use manfil_emulator::EMULATOR;
use manfil_macro::{error, render_force, succ};
use manfil_parser::app::PassthroughForm;
use manfil_shared::data::Data;

use crate::Actor;

pub struct Passthrough;

impl Actor for Passthrough {
	type Form = PassthroughForm;

	const NAME: &str = "passthrough";

	fn act(cx: &mut Ctx, PassthroughForm { id }: Self::Form) -> Result<Data> {
		if cx.term.is_none() {
			succ!();
		}

		if EMULATOR.probe.id != id || !EMULATOR.needs_passthrough() {
			succ!();
		}

		if let Err(e) = EMULATOR.restart() {
			error!("Failed to request terminal capabilities through tmux: {e}");
		} else {
			render_force!();
		}

		succ!();
	}
}
