use std::{env, path::PathBuf, sync::LazyLock};

use manfil_shim::Uzers;

pub struct Xdg;

impl Xdg {
	pub(super) fn load() {
		Self::config_dir();
		Self::asset_dir();
		Self::state_dir();
		Self::runtime_dir();
		Self::temp_dir();
	}

	pub fn config_dir() -> &'static PathBuf {
		static DIR: LazyLock<PathBuf> = LazyLock::new(Xdg::load_config_dir);
		&DIR
	}

	fn load_config_dir() -> PathBuf {
		if let Some(p) = env::var_os("MANFIL_CONFIG_HOME").map(PathBuf::from)
			&& p.is_absolute()
		{
			return p;
		}

		#[cfg(windows)]
		{
			dirs::config_dir().map(|p| p.join("manfil\\config")).expect("Failed to get config directory")
		}
		#[cfg(unix)]
		{
			env::var_os("XDG_CONFIG_HOME")
				.map(PathBuf::from)
				.filter(|p| p.is_absolute())
				.map(|p| p.join("manfil"))
				.or_else(|| dirs::home_dir().map(|h| h.join(".config/manfil")))
				.expect("Failed to get config directory")
		}
	}

	pub fn asset_dir() -> &'static PathBuf {
		static DIR: LazyLock<PathBuf> = LazyLock::new(Xdg::load_asset_dir);
		&DIR
	}

	fn load_asset_dir() -> PathBuf {
		#[cfg(windows)]
		{
			dirs::cache_dir().map(|p| p.join("manfil")).expect("Failed to get asset directory")
		}
		#[cfg(unix)]
		{
			env::var_os("XDG_CACHE_HOME")
				.map(PathBuf::from)
				.filter(|p| p.is_absolute())
				.map(|p| p.join("manfil"))
				.or_else(|| dirs::home_dir().map(|h| h.join(".cache/manfil")))
				.expect("Failed to get asset directory")
		}
	}

	pub fn state_dir() -> &'static PathBuf {
		static DIR: LazyLock<PathBuf> = LazyLock::new(Xdg::load_state_dir);
		&DIR
	}

	fn load_state_dir() -> PathBuf {
		#[cfg(windows)]
		{
			dirs::data_dir().map(|p| p.join("manfil\\state")).expect("Failed to get state directory")
		}
		#[cfg(unix)]
		{
			env::var_os("XDG_STATE_HOME")
				.map(PathBuf::from)
				.filter(|p| p.is_absolute())
				.map(|p| p.join("manfil"))
				.or_else(|| dirs::home_dir().map(|h| h.join(".local/state/manfil")))
				.expect("Failed to get state directory")
		}
	}

	pub fn runtime_dir() -> &'static PathBuf {
		static DIR: LazyLock<PathBuf> = LazyLock::new(Xdg::load_runtime_dir);
		&DIR
	}

	fn load_runtime_dir() -> PathBuf {
		let mut p = env::var_os("XDG_RUNTIME_DIR")
			.map(PathBuf::from)
			.filter(|p| p.is_absolute())
			.unwrap_or_else(env::temp_dir);

		p.push(format!("manfil+{}", Uzers::uid_or_zero()));
		p
	}

	pub fn temp_dir() -> &'static PathBuf {
		static DIR: LazyLock<PathBuf> = LazyLock::new(Xdg::load_temp_dir);
		&DIR
	}

	fn load_temp_dir() -> PathBuf {
		let mut p = env::temp_dir();
		assert!(p.is_absolute(), "Temporary directory path is not absolute");

		p.push(format!("manfil-{}", Uzers::uid_or_zero()));
		p
	}
}
