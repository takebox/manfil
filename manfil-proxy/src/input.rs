use tokio::sync::mpsc;
use manfil_dds::Pubsub;
use manfil_macro::{emit, log_if_err, relay};
use manfil_shim::strum::IntoStr;
use manfil_widgets::input::{InputEvent, InputOpt};

pub struct InputProxy;

impl InputProxy {
	pub fn show(mut opt: InputOpt) -> mpsc::UnboundedReceiver<InputEvent> {
		let (tx, rx) = mpsc::unbounded_channel();
		opt = opt.with_cb(move |event| {
			log_if_err!(Pubsub::pub_after_input((&event).into_str(), event.value()));
			tx.send(event).ok();
		});

		emit!(Call(relay!(input:show).with_any("opt", opt)));
		rx
	}
}
