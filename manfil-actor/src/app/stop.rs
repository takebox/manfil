use anyhow::Result;
use tokio::task;
use manfil_core::Ctx;
use manfil_emulator::EMULATOR;
use manfil_macro::succ;
use manfil_parser::app::StopForm;
use manfil_scheduler::AppProxy;
use manfil_shared::data::Data;

use crate::Actor;

pub struct Stop;

impl Actor for Stop {
	type Form = StopForm;

	const NAME: &str = "stop";

	fn act(cx: &mut Ctx, Self::Form { replier }: Self::Form) -> Result<Data> {
		if EMULATOR.probe.pending().is_some() {
			task::spawn_local(async move {
				EMULATOR.probe.wait().await;
				AppProxy::stop_with(replier);
			});
			succ!();
		}

		cx.active_mut().preview_mut().reset_image();

		cx.term = None;

		if let Some(replier) = replier {
			replier.send(Ok(Data::Nil)).ok();
		}

		succ!();
	}
}
