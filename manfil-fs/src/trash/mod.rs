manfil_macro::mod_flat!(entries entry lua trash_id);

#[cfg(not(trash_unsupported))]
manfil_macro::mod_flat!(common);

#[cfg(target_os = "macos")]
manfil_macro::mod_flat!(macos);

#[cfg(windows)]
manfil_macro::mod_flat!(windows);

#[cfg(trash_freedesktop)]
manfil_macro::mod_flat!(freedesktop);

#[cfg(trash_unsupported)]
manfil_macro::mod_flat!(unsupported);

manfil_macro::mod_flat!(traits);
