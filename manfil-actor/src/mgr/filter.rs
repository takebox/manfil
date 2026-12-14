use std::time::Duration;

use anyhow::Result;
use tokio::pin;
use tokio_stream::{StreamExt, wrappers::UnboundedReceiverStream};
use manfil_config::MANFIL;
use manfil_core::{Ctx, mgr::FilterOpt};
use manfil_macro::succ;
use manfil_parser::mgr::FilterForm;
use manfil_proxy::MgrProxy;
use manfil_shared::{Debounce, data::Data};
use manfil_widgets::input::InputEvent;

use crate::{Actor, input};

pub struct Filter;

impl Actor for Filter {
	type Form = FilterForm;

	const NAME: &str = "filter";

	fn act(cx: &mut Ctx, Self::Form { opt }: Self::Form) -> Result<Data> {
		let input = input!(cx, MANFIL.input.filter())?;

		tokio::spawn(async move {
			let rx = Debounce::new(UnboundedReceiverStream::new(input), Duration::from_millis(50));
			pin!(rx);

			while let Some(event) = rx.next().await {
				let done = event.is_submit();
				let (InputEvent::Submit(s) | InputEvent::Type(s)) = event else { continue };

				MgrProxy::filter_do(FilterOpt { query: s.into(), case: opt.case, done });
			}
		});
		succ!();
	}
}
