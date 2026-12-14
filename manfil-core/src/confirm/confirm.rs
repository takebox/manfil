use teli_core::text::Line;
use teli_widgets::paragraph::Paragraph;
use manfil_binding::position::Position;
use manfil_shared::CompletionToken;

#[derive(Default)]
pub struct Confirm {
	pub title: Line<'static>,
	pub body:  Paragraph<'static>,
	pub list:  Paragraph<'static>,

	pub position: Position,
	pub offset:   usize,

	pub token:   CompletionToken,
	pub visible: bool,
}
