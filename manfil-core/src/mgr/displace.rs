use manfil_fs::file::File;
use manfil_macro::impl_data_any;
use manfil_shared::url::UrlBuf;

#[derive(Clone, Debug)]
pub struct DisplaceOpt {
	pub to:   Result<File, manfil_shim::fs::Error>,
	pub from: UrlBuf,
}

impl_data_any!(DisplaceOpt);
