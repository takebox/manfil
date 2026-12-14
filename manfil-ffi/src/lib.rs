manfil_macro::mod_pub!(device locale mount shm);

manfil_macro::mod_flat!(fns);

#[cfg(target_os = "macos")]
manfil_macro::mod_flat!(bsd_flags io_kit xattr);

#[cfg(windows)]
manfil_macro::mod_flat!(com message_loop);
