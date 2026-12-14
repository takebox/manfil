use manfil_config::MANFIL;
use manfil_fs::Xdg;
use manfil_macro::outln;

use crate::cache::Cache;

impl Cache {
	pub(crate) fn clear() -> anyhow::Result<()> {
		let path = &MANFIL.preview.cache_dir;

		if path == Xdg::temp_dir() {
			outln!("Clearing cache directory: \n{path:?}")?;
			std::fs::remove_dir_all(path)?;
		} else {
			outln!(
				"You've changed the default cache directory, for your data's safety, please clear it manually: \n{path:?}"
			)?;
		}

		Ok(())
	}
}
