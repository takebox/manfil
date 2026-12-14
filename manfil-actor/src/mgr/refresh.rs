use anyhow::Result;
use manfil_core::Ctx;
use manfil_fs::CWD;
use manfil_macro::{succ, tab};
use manfil_parser::VoidForm;
use manfil_shared::{data::Data, url::UrlLike};
use manfil_watcher::MgrProxy;

use crate::Actor;

pub struct Refresh;

impl Actor for Refresh {
	type Form = VoidForm;

	const NAME: &str = "refresh";

	fn act(cx: &mut Ctx, _: Self::Form) -> Result<Data> {
		CWD.set(cx.active().cwd(), Self::cwd_changed);

		let tab = tab!(cx);
		cx.core.mgr.watcher.refresher.request(
			[Some(&mut tab.current), tab.parent.as_mut()]
				.into_iter()
				.flatten()
				.filter(|f| f.is_absolute() || !f.auth().is_local())
				.map(|f| f.take_refresh()),
		);

		succ!()
	}
}

impl Refresh {
	fn cwd_changed() {
		if !CWD.load().auth().is_local() {
			MgrProxy::watch();
		}
	}
}
