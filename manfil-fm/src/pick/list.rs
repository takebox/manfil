use teli_core::{buffer::Buffer, layout::{Margin, Rect}, widgets::{StatefulWidget, Widget}};
use teli_widgets::{list::ListItem, scrollbar::{Scrollbar, ScrollbarOrientation, ScrollbarState}};
use manfil_config::THEME;
use manfil_core::Core;
use manfil_widgets::Scrollable;

pub(crate) struct List<'a> {
	core: &'a Core,
}

impl<'a> List<'a> {
	pub(crate) fn new(core: &'a Core) -> Self { Self { core } }
}

impl Widget for List<'_> {
	fn render(self, area: Rect, buf: &mut Buffer) {
		let pick = &self.core.pick;

		// Vertical scrollbar
		if pick.total() > pick.limit() {
			Scrollbar::new(ScrollbarOrientation::VerticalRight).render(
				area,
				buf,
				&mut ScrollbarState::new(pick.total()).position(pick.cursor),
			);
		}

		// List content
		let inner = area.inner(Margin::new(1, 0));
		let items = pick.window().map(|(i, v)| {
			if i == pick.cursor {
				ListItem::new(format!(" {v}")).style(THEME.pick.active.get())
			} else {
				ListItem::new(format!("  {v}")).style(THEME.pick.inactive.get())
			}
		});
		Widget::render(teli_widgets::list::List::new(items), inner, buf);
	}
}
