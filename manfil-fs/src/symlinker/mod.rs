manfil_macro::mod_flat!(symlinker);

#[cfg(unix)]
manfil_macro::mod_flat!(unix);

#[cfg(windows)]
manfil_macro::mod_flat!(windows);
