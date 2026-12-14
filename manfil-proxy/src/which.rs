use tokio::sync::mpsc;
use manfil_config::keymap::ChordArc;
use manfil_core::which::WhichOpt;
use manfil_macro::{emit, relay};
use manfil_shared::Layer;

pub struct WhichProxy;

impl WhichProxy {
	pub async fn activate(cands: Vec<ChordArc>, silent: bool) -> Option<ChordArc> {
		let (tx, mut rx) = mpsc::unbounded_channel();
		emit!(Call(relay!(which:activate).with_any("opt", WhichOpt {
			tx: Some(tx),
			layer: Layer::Null,
			cands,
			times: 0,
			silent,
		})));
		rx.recv().await?
	}
}
