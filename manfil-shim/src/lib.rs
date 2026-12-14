manfil_macro::mod_pub!(anyhow arc_swap bytes cell clap_complete fs indexmap io log mlua path teli rustls serde strum tokio toml vec utf8 wtf8);

manfil_macro::mod_flat!(compact_string iterator option os_str percent_encoding result sstr str tests twox uzers);

#[cfg(windows)]
manfil_macro::mod_flat!(win32);

#[cfg(unix)]
manfil_macro::mod_flat!(posix);

pub fn init() -> ::anyhow::Result<()> {
	_ = fdlimit::raise_fd_limit();

	log::LOG_LEVEL.replace(<_>::from(std::env::var("MANFIL_LOG").unwrap_or_default()));

	#[cfg(unix)]
	Uzers::init();

	rustls::init()?;

	Ok(())
}
