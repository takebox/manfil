#[macro_export]
macro_rules! deprecate {
	($content:expr) => {{
		static WARNED: std::sync::atomic::AtomicBool = std::sync::atomic::AtomicBool::new(false);
		if !WARNED.swap(true, std::sync::atomic::Ordering::Relaxed) {
			manfil_macro::emit!(Call(
				manfil_shared::event::Action::new_relay("app:deprecate").with("content", $content)
			));
		}
	}};
}
