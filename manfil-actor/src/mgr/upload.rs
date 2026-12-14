use anyhow::Result;
use manfil_core::Ctx;
use manfil_macro::succ;
use manfil_parser::mgr::UploadForm;
use manfil_shared::data::Data;

use crate::Actor;

pub struct Upload;

impl Actor for Upload {
	type Form = UploadForm;

	const NAME: &str = "upload";

	fn act(cx: &mut Ctx, form: Self::Form) -> Result<Data> {
		for url in form.urls {
			cx.tasks.scheduler.file_upload(url);
		}
		succ!();
	}
}
