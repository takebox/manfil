use notify::Result;
use tokio::sync::mpsc;
use manfil_shared::url::AsUrl;

use crate::{Refresher, Reporter, Watchee, local, r#virtual};

pub(crate) struct Backend {
	local:               local::Local,
	r#virtual:           r#virtual::Virtual,
	pub(super) reporter: Reporter,
}

impl Backend {
	pub(crate) fn serve(refresher: Refresher) -> Self {
		#[cfg(any(target_os = "linux", target_os = "macos", windows))]
		manfil_fs::mounts::Partitions::monitor(&manfil_fs::mounts::PARTITIONS, || {
			crate::MgrProxy::watch();
			crate::MgrProxy::refresh();
			manfil_macro::log_if_err!(manfil_dds::Pubsub::pub_after_mount())
		});

		let (local_tx, local_rx) = mpsc::unbounded_channel();
		let (virtual_tx, virtual_rx) = mpsc::unbounded_channel();
		let reporter = Reporter { local_tx, virtual_tx, refresher };

		Self {
			local: local::Local::serve(local_rx, reporter.clone()),
			r#virtual: r#virtual::Virtual::serve(virtual_rx, reporter.clone()),
			reporter,
		}
	}

	pub(super) fn watch(&mut self, watchee: &Watchee) -> Result<()> {
		match watchee {
			Watchee::Local(..) => self.local.watch(watchee),
			Watchee::Virtual(_) => self.r#virtual.watch(watchee),
		}
	}

	pub(super) fn unwatch(&mut self, watchee: &Watchee) -> Result<()> {
		match watchee {
			Watchee::Local(..) => self.local.unwatch(watchee),
			Watchee::Virtual(_) => self.r#virtual.unwatch(watchee),
		}
	}

	pub(super) async fn sync(mut self) -> Self {
		self.local.sync().await;
		self.r#virtual.sync();
		self
	}

	pub(super) fn on_watch(&mut self, url: impl AsUrl) {
		self.local.on_watch(url.as_url());
		self.r#virtual.on_watch(url.as_url());
	}
}
