use std::path::PathBuf;

use manfil_shared::url::UrlBuf;

use crate::path::{clean_url, expand_url};

pub fn sanitize_path(path: PathBuf) -> Option<PathBuf> {
	clean_url(manfil_fs::engine::local::try_absolute(expand_url(UrlBuf::from(path)))?)
		.into_local()
		.filter(|p| p.is_empty() || p.is_absolute())
}
