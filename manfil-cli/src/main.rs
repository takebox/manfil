manfil_macro::mod_pub!(cache cmp dds env package shared);

manfil_macro::mod_flat!(args);

use clap::Parser;
use manfil_macro::{errln, outln};
use manfil_shim::anyhow::ErrorExt;

#[tokio::main]
async fn main() -> anyhow::Result<()> {
	let _events = manfil_headless::init_common()?;

	let Err(e) = run().await else { return Ok(()) };
	if e.is_io_error(std::io::ErrorKind::BrokenPipe) { Ok(()) } else { Err(e) }
}

async fn run() -> anyhow::Result<()> {
	manfil_version::setup!();

	match Args::parse().command {
		Command::Emit(cmd) => {
			manfil_boot::init_default();
			let _dds = manfil_dds::init();
			if let Err(e) = dds::Dds::shot("dds-emit", CommandPub::receiver()?, &cmd.body()?).await {
				errln!("Cannot emit command: {e}")?;
				std::process::exit(1);
			}
		}

		Command::EmitTo(cmd) => {
			manfil_boot::init_default();
			let _dds = manfil_dds::init();
			if let Err(e) = dds::Dds::shot("dds-emit", cmd.receiver, &cmd.body()?).await {
				errln!("Cannot emit command: {e}")?;
				std::process::exit(1);
			}
		}

		Command::Exec(cmd) => {
			manfil_boot::init_default();
			let _dds = manfil_dds::init();

			match dds::Dds::exec(cmd).await {
				Ok(data) => outln!("{}", serde_json::to_string(&data)?)?,
				Err(e) => {
					errln!("Cannot execute command: {e}")?;
					std::process::exit(1);
				}
			}
		}

		Command::Pkg(cmd) => {
			package::init()?;

			let mut pkg = package::Package::load().await?;
			match cmd {
				CommandPkg::Add { ids } => pkg.add_many(&ids).await?,
				CommandPkg::Delete { ids, discard } => pkg.delete_many(&ids, discard).await?,
				CommandPkg::Install { discard } => pkg.install(discard).await?,
				CommandPkg::List => pkg.print()?,
				CommandPkg::Upgrade { ids, discard } => pkg.upgrade_many(&ids, discard).await?,
			}
		}

		Command::Pub(cmd) => {
			manfil_boot::init_default();
			let _dds = manfil_dds::init();
			if let Err(e) = dds::Dds::shot(&cmd.kind, CommandPub::receiver()?, &cmd.body()?).await {
				errln!("Cannot send message: {e}")?;
				std::process::exit(1);
			}
		}

		Command::PubTo(cmd) => {
			manfil_boot::init_default();
			let _dds = manfil_dds::init();
			if let Err(e) = dds::Dds::shot(&cmd.kind, cmd.receiver, &cmd.body()?).await {
				errln!("Cannot send message: {e}")?;
				std::process::exit(1);
			}
		}

		Command::Sub(cmd) => {
			manfil_boot::init_default();
			let _dds = manfil_dds::init();
			dds::Dds::draw(cmd.kinds.split(',').collect()).await?;

			tokio::signal::ctrl_c().await?;
		}

		Command::Cache(cmd) => {
			manfil_tty::init();
			manfil_config::setup()?;

			match cmd {
				CommandCache::Clear => {
					cache::Cache::clear()?;
				}
			}
		}

		Command::Env => {
			manfil_tty::init();
			manfil_term::setup()?;
			manfil_config::setup()?;
			outln!("{}", env::Env::print().await?)?;
		}

		Command::Cmp(cmp) => cmp.complete()?,
	}

	Ok(())
}
