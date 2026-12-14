use std::time::{Duration, Instant};

use teli_core::text::Text;
use teli_widgets::paragraph::Wrap;
use unicode_width::UnicodeWidthStr;

use manfil_shim::teli::TextIter;
use super::NOTIFY_BORDER;
use crate::notify::{MessageLevel, MessageOpt};

pub struct Message {
	pub title:   String,
	pub content: String,
	pub level:   MessageLevel,
	pub timeout: Duration,

	pub instant: Instant,
	pub percent: u8,

	title_width:   usize, // Width of title without icon
	content_width: usize, // Width of longest line in content
}

impl From<MessageOpt> for Message {
	fn from(mut opt: MessageOpt) -> Self {
		opt.title.truncate(opt.title.lines().next().unwrap_or_default().len());

		let title_width = opt.title.width();
		let content_width = opt.content.lines().map(|s| s.width()).max().unwrap_or(0);

		Self {
			title: opt.title,
			content: opt.content,
			level: opt.level,
			timeout: opt.timeout,

			instant: Instant::now(),
			percent: 0,

			title_width,
			content_width,
		}
	}
}

impl PartialEq for Message {
	fn eq(&self, other: &Self) -> bool {
		self.level == other.level && self.content == other.content && self.title == other.title
	}
}

impl Message {
	pub fn width(&self) -> usize {
		let icon_width = self.level.icon().width() + /* Space */ 1;

		self.content_width.max(self.title_width + icon_width) + NOTIFY_BORDER as usize
	}

	pub fn height(&self, width: u16) -> usize {
		let text: Text = self.content.clone().into();
		let mut count = 0;
		let mut lines = TextIter::new(&text, Wrap { trim: false }, width.saturating_sub(NOTIFY_BORDER));
		while lines.next().is_some() { count += 1; }
		count + NOTIFY_BORDER as usize
	}
}
