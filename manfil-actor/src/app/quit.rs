use std::process;

use anyhow::Result;
use tokio::{join, task};
use manfil_boot::BOOT;
use manfil_core::Ctx;
use manfil_emulator::EMULATOR;
use manfil_fs::engine::{Engine, local::Local};
use manfil_macro::succ;
use manfil_parser::app::QuitForm;
use manfil_shared::{data::Data, strand::{StrandBuf, StrandLike, ToStrand}, url::UrlBuf};
use manfil_tui::Raterm;

use crate::Actor;

pub struct Quit;

impl Actor for Quit {
	type Form = QuitForm;

	const NAME: &str = "quit";

	fn act(cx: &mut Ctx, Self::Form { opt }: Self::Form) -> Result<Data> {
		cx.tasks.shutdown();
		cx.mgr.shutdown();
		manfil_plugin::shutdown();

		let cwd = cx.mgr.cwd().to_owned();
		task::spawn_local(async move {
			_ = join!(
				manfil_dds::shutdown(),
				manfil_dds::STATE.drain(),
				Self::cwd_to_file(&cwd, opt.no_cwd_file),
				Self::selected_to_file(opt.selected),
				EMULATOR.probe.wait(),
			);

			Raterm::stop();
			process::exit(opt.code);
		});

		succ!();
	}
}

impl Quit {
	async fn cwd_to_file(cwd: &UrlBuf, no: bool) {
		if let Some(p) = BOOT.cwd_file.as_ref().filter(|_| !no) {
			Local::regular(p).write(cwd.to_strand().encoded_bytes()).await.ok();
		}
	}

	async fn selected_to_file(selected: Option<StrandBuf>) {
		if let (Some(s), Some(p)) = (selected, &BOOT.chooser_file) {
			Local::regular(p).write(s.encoded_bytes()).await.ok();
		}
	}
}
