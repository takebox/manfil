use anyhow::Result;
use manfil_core::Ctx;
use manfil_macro::succ;
use manfil_shared::data::Data;
use manfil_vfs::Completer;
use manfil_widgets::input::parser::CompleteOpt;

use crate::{Actor, act};

pub struct Complete;

impl Actor for Complete {
	type Form = CompleteOpt;

	const NAME: &str = "complete";

	fn act(cx: &mut Ctx, mut form: Self::Form) -> Result<Data> {
		let Some(mut guard) = cx.input.lock_mut() else {
			succ!();
		};

		if guard.ticket.current() != form.ticket {
			succ!();
		}

		// Resolve the completion value.
		let completer = Completer::new(guard.partition().0);
		let (key, _) = completer.parse()?;
		if let Some(new) = completer.resolve(&key, &form) {
			form.value = Some(new);
		}

		act!(complete, guard, form)
	}
}
