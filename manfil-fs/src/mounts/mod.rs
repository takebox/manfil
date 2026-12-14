manfil_macro::mod_flat!(partition partitions);

#[cfg(target_os = "linux")]
manfil_macro::mod_flat!(linux);

#[cfg(target_os = "macos")]
manfil_macro::mod_flat!(macos);

#[cfg(windows)]
manfil_macro::mod_flat!(windows);

#[cfg(mount_bsd)]
manfil_macro::mod_flat!(bsd);

#[cfg(mount_unsupported)]
manfil_macro::mod_flat!(unsupported);
