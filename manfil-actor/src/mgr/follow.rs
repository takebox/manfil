use anyhow::Result;
use manfil_core::{Ctx, mgr::CdSource};
use manfil_fs::path::clean_url;
use manfil_macro::succ;
use manfil_parser::VoidForm;
use manfil_shared::{data::Data, url::UrlLike};

use crate::{Actor, act};

pub struct Follow;

impl Actor for Follow {
	type Form = VoidForm;

	const NAME: &str = "follow";

	fn act(cx: &mut Ctx, _: Self::Form) -> Result<Data> {
		let Some(file) = cx.hovered() else { succ!() };
		let Some(link_to) = file.extra.link_to() else { succ!() };
		let Some(parent) = file.parent() else { succ!() };
		let Ok(joined) = parent.try_join(link_to) else { succ!() };
		act!(mgr:reveal, cx, (clean_url(joined), CdSource::Follow))
	}
}
