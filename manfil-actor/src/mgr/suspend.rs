use anyhow::Result;
use manfil_core::Ctx;
use manfil_macro::succ;
use manfil_parser::VoidForm;
use manfil_shared::data::Data;

use crate::Actor;

pub struct Suspend;

impl Actor for Suspend {
	type Form = VoidForm;

	const NAME: &str = "suspend";

	fn act(_: &mut Ctx, _: Self::Form) -> Result<Data> {
		#[cfg(unix)]
		if !manfil_shared::session_leader() {
			unsafe {
				libc::raise(libc::SIGTSTP);
			}
		}
		succ!();
	}
}
