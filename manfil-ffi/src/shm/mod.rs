manfil_macro::mod_flat!(common);

#[cfg(unix)]
manfil_macro::mod_flat!(unix);

#[cfg(windows)]
manfil_macro::mod_flat!(windows);

#[cfg(not(any(unix, windows)))]
manfil_macro::mod_flat!(unsupported);
