use anyhow::Result;
use manfil_core::{Ctx, input::InputMutGuard};
use manfil_macro::succ;
use manfil_parser::VoidForm;
use manfil_shared::data::Data;

use crate::Actor;

pub struct Remember;

impl Actor for Remember {
	type Form = VoidForm;

	const NAME: &str = "remember";

	fn act(cx: &mut Ctx, _: Self::Form) -> Result<Data> {
		let Some(mut input) = cx.input.lock_mut() else {
			succ!();
		};

		match &mut input {
			InputMutGuard::Main(input) => {
				input.histories.remember(&input.main.history.name, input.main.value());
			}
			InputMutGuard::Alt(input, guard) => {
				input.histories.remember(&guard.history.name, guard.value());
			}
		}

		input.history.take();
		succ!();
	}
}
