use crate::{Manfil, keymap::Keymap, theme::Theme, vfs::Vfs};

pub(crate) struct Preset;

impl Preset {
	pub(super) fn manfil() -> Result<Manfil, toml::de::Error> {
		toml::from_str(&manfil_macro::config_preset!("manfil"))
	}

	pub(super) fn keymap() -> Result<Keymap, toml::de::Error> {
		toml::from_str(&manfil_macro::config_preset!("keymap"))
	}

	pub(super) fn vfs() -> Result<Vfs, toml::de::Error> {
		toml::from_str(&manfil_macro::config_preset!("vfs"))
	}

	pub(super) fn theme(light: bool) -> Result<Theme, toml::de::Error> {
		toml::from_str(&if light {
			manfil_macro::theme_preset!("light")
		} else {
			manfil_macro::theme_preset!("dark")
		})
	}
}
