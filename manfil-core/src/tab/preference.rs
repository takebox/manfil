use std::sync::Arc;

use manfil_config::MANFIL;
use manfil_fs::FilesSorter;

#[derive(Clone, PartialEq)]
pub struct Preference {
	// Display
	pub name:        String,
	pub linemode:    Arc<String>,
	pub show_hidden: bool,

	// Sorting
	pub sorter: FilesSorter,
}

impl Default for Preference {
	fn default() -> Self {
		Self {
			// Display
			name:        String::new(),
			linemode:    MANFIL.mgr.linemode.load_full(),
			show_hidden: MANFIL.mgr.show_hidden.get(),

			// Sorting
			sorter: FilesSorter {
				by:        MANFIL.mgr.sort_by.get(),
				sensitive: MANFIL.mgr.sort_sensitive.get(),
				reverse:   MANFIL.mgr.sort_reverse.get(),
				dir_first: MANFIL.mgr.sort_dir_first.get(),
				translit:  MANFIL.mgr.sort_translit.get(),
				fallback:  MANFIL.mgr.sort_fallback.get(),
			},
		}
	}
}
