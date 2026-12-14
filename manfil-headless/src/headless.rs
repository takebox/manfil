use tokio::sync::mpsc::UnboundedReceiver;
use manfil_shared::event::EventRx;

#[must_use = "Keep the receivers alive while using headless services"]
pub struct Headless {
	_events: EventRx,
	_dds:    UnboundedReceiver<String>,
}

pub async fn init() -> anyhow::Result<Headless> {
	let events = init_common()?;

	manfil_boot::init_default();

	manfil_config::try_init(true)?;

	let dds = manfil_dds::init();

	manfil_plugin::setup().await?;

	Ok(Headless { _events: events, _dds: dds })
}

pub fn init_common() -> anyhow::Result<EventRx> {
	manfil_shim::init()?;

	let events = manfil_shared::init();

	manfil_fs::init();

	manfil_vfs::init();

	manfil_runner::init();

	Ok(events)
}
