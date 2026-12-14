extern crate self as manfil_fs;

manfil_macro::mod_pub!(stat casefold copier remover file files mounts mover path engine identity scanner trash op splatter symlinker);

manfil_macro::mod_flat!(auth cwd entries filter fns hash normalizer sorter sorting stage url xdg);

use std::sync::OnceLock;

pub static VINBOX_FS: OnceLock<vinbox_fs::VinboxFs> = OnceLock::new();

pub fn init() {
	CWD.init(<_>::default());

	if let Ok(fs) = vinbox_fs::VinboxFs::new() {
		let _ = VINBOX_FS.set(fs);
	}

	Xdg::load();
}
