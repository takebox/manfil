manfil_macro::mod_flat!(date_field date_parser error locale state strftime time_field time_parser width);

#[cfg(target_os = "macos")]
manfil_macro::mod_flat!(macos);

#[cfg(all(unix, not(target_os = "macos")))]
manfil_macro::mod_flat!(unix);

#[cfg(windows)]
manfil_macro::mod_flat!(windows);
