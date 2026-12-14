use anyhow::Result;
use manfil_core::Ctx;
use manfil_macro::succ;
use manfil_parser::{mgr::StashForm, spark::SparkKind};
use manfil_shared::{Source, data::Data, url::{AsUrl, UrlLike}};

use crate::Actor;

pub struct Stash;

impl Actor for Stash {
	type Form = StashForm;

	const NAME: &str = "stash";

	fn act(cx: &mut Ctx, form: Self::Form) -> Result<Data> {
		if form.target.is_absolute() && !form.target.is_view() {
			cx.tab_mut().backstack.push(form.target.as_url());
		}

		succ!()
	}

	fn hook(cx: &Ctx, _form: &Self::Form) -> Option<SparkKind> {
		match cx.source() {
			Source::Ind => Some(SparkKind::IndStash),
			Source::Relay => Some(SparkKind::RelayStash),
			_ => None,
		}
	}
}
