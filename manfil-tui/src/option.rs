use manfil_config::MANFIL;

pub(super) struct RatermOption {
	pub mouse: bool,
}

impl Default for RatermOption {
	fn default() -> Self { Self { mouse: !MANFIL.mgr.mouse_events.get().is_empty() } }
}
