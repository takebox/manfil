#[cfg(all(not(target_os = "macos"), not(target_os = "windows")))]
#[global_allocator]
static GLOBAL: tikv_jemallocator::Jemalloc = tikv_jemallocator::Jemalloc;

extern crate self as manfil_fm;

manfil_macro::mod_pub!(app cmp confirm help input mgr notify pick spot tasks which);

manfil_macro::mod_flat!(completion dispatcher executor logs panic renderer root router signals);

#[tokio::main]
async fn main() -> anyhow::Result<()> {
	Completion::complete()?;

	let events = manfil_headless::init_common()?;

	manfil_tty::init();

	manfil_emulator::init();

	manfil_boot::init();

	let _logs = manfil_fm::init()?;

	manfil_ffi::run(manfil_fm::serve(events)).await
}

fn init() -> anyhow::Result<Logs> {
	let logs = Logs::start()?;

	Signals::start()?;

	Panic::install();

	Ok(logs)
}

async fn serve(events: manfil_shared::event::EventRx) -> anyhow::Result<()> {
	manfil_version::setup!();

	manfil_term::setup()?;

	let _deinit = manfil_emulator::setup()?;

	manfil_config::setup()?;

	manfil_dds::serve();

	manfil_plugin::setup().await?;

	app::App::serve(events).await
}
