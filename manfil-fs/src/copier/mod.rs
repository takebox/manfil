manfil_macro::mod_flat!(copier progress);

#[cfg(unix)]
manfil_macro::mod_flat!(common);

#[cfg(any(target_os = "linux", target_os = "android"))]
manfil_macro::mod_flat!(linux);

#[cfg(target_os = "macos")]
manfil_macro::mod_flat!(copystate decmpfs macos);

#[cfg(windows)]
manfil_macro::mod_flat!(windows);

#[cfg(all(unix, not(any(target_os = "linux", target_os = "android", target_os = "macos"))))]
manfil_macro::mod_flat!(fallback);
