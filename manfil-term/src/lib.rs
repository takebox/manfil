mod macros;

manfil_macro::mod_flat!(dimension error semaphore term timeout);

manfil_macro::mod_pub!(dnd event parser restorer source stream terminal waker);

pub fn setup() -> anyhow::Result<()> {
	TERM.init(terminal::Terminal::new(&manfil_tty::TTY)?);

	Ok(())
}
