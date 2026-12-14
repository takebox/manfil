use std::time::Duration;

use anyhow::Result;
use tokio::pin;
use tokio_stream::{StreamExt, wrappers::UnboundedReceiverStream};
use manfil_config::MANFIL;
use manfil_core::{Ctx, mgr::FindDoOpt};
use manfil_macro::succ;
use manfil_parser::mgr::FindForm;
use manfil_proxy::MgrProxy;
use manfil_shared::{Debounce, data::Data};
use manfil_widgets::input::InputEvent;

use crate::{Actor, input};

pub struct Find;

impl Actor for Find {
	type Form = FindForm;

	const NAME: &str = "find";

	fn act(cx: &mut Ctx, form: Self::Form) -> Result<Data> {
		let input = input!(cx, MANFIL.input.find(form.prev))?;

		tokio::spawn(async move {
			let rx = Debounce::new(UnboundedReceiverStream::new(input), Duration::from_millis(50));
			pin!(rx);

			while let Some(InputEvent::Submit(s) | InputEvent::Type(s)) = rx.next().await {
				MgrProxy::find_do(FindDoOpt { query: s.into(), prev: form.prev, case: form.case });
			}
		});
		succ!();
	}
}
