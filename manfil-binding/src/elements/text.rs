use std::{any::TypeId, mem};

use ansi_to_tui::IntoText;
use mlua::{AnyUserData, BorrowedBytes, ExternalError, ExternalResult, FromLua, IntoLua, Lua, MetaMethod, Table, UserData, UserDataMethods, Value};
use ratatui_core::text::{Line as RatatuiLine, Text as RatatuiText};
use teli_core::widgets::Widget;
use manfil_shim::{fs::Error, teli::TextIter};

use super::{Area, Line, Span, Wrap};
use crate::elements::{Align, Spatial};

const EXPECTED: &str = "expected a string, Line, Span, or a table of them";

#[derive(Clone, Debug, Default)]
pub struct Text {
	area: Area,

	// TODO: block
	pub(crate) inner: teli_core::text::Text<'static>,
	wrap:             Wrap,
	scroll:           teli_core::layout::Position,
}

impl Text {
	pub fn compose(lua: &Lua) -> mlua::Result<Value> {
		let new = lua.create_function(|_, (_, text): (Table, Self)| Ok(text))?;

		let parse = lua.create_function(|_, code: BorrowedBytes| {
			let ratatui_text: RatatuiText = code.into_text().into_lua_err()?;
			let inner = convert_text(ratatui_text);
			Ok(Self { inner, ..Default::default() })
		})?;

		let text = lua.create_table_from([("parse", parse)])?;
		text.set_metatable(Some(lua.create_table_from([(MetaMethod::Call.name(), new)])?))?;
		text.into_lua(lua)
	}

	pub fn wrap(mut self, wrap: impl Into<Wrap>) -> Self {
		self.wrap = wrap.into();
		self
	}

	pub(crate) fn line_count(&self, width: u16) -> usize {
		let Some(wrap) = self.wrap.0 else {
			return self.inner.height();
		};

		let mut lines = TextIter::new(&self.inner, wrap, width);
		let mut count = 0;
		while lines.next().is_some() {
			count += 1;
		}
		count
	}

	pub(crate) fn needs_upgrade(&self) -> bool {
		self.wrap.is_some() || self.scroll != Default::default()
	}
}

impl From<teli_core::text::Text<'static>> for Text {
	fn from(inner: teli_core::text::Text<'static>) -> Self { Self { inner, ..Default::default() } }
}

impl From<String> for Text {
	fn from(value: String) -> Self { Self { inner: value.into(), ..Default::default() } }
}

impl TryFrom<Table> for Text {
	type Error = mlua::Error;

	fn try_from(tb: Table) -> Result<Self, Self::Error> {
		let mut lines = Vec::with_capacity(tb.raw_len());
		for v in tb.sequence_values() {
			lines.push(match v? {
				Value::String(s) => s.to_string_lossy().into(),
				Value::UserData(ud) => match ud.type_id() {
					Some(t) if t == TypeId::of::<Span>() => ud.take::<Span>()?.0.into(),
					Some(t) if t == TypeId::of::<Line>() => ud.take::<Line>()?.inner,
					Some(t) if t == TypeId::of::<Error>() => ud.take::<Error>()?.to_string().into(),
					_ => Err(EXPECTED.into_lua_err())?,
				},
				_ => Err(EXPECTED.into_lua_err())?,
			})
		}
		Ok(Self { inner: lines.into(), ..Default::default() })
	}
}

impl From<Text> for teli_core::text::Text<'static> {
	fn from(value: Text) -> Self { value.inner }
}

impl From<Text> for teli_widgets::paragraph::Paragraph<'static> {
	fn from(mut value: Text) -> Self {
		let align = value.inner.alignment.take();
		let style = mem::take(&mut value.inner.style);

		let mut p = teli_widgets::paragraph::Paragraph::new(value.inner).style(style);
		if let Some(align) = align {
			p = p.alignment(align);
		}
		if let Some(wrap) = value.wrap.0 {
			p = p.wrap(wrap);
		}
		p.scroll((value.scroll.y, value.scroll.x))
	}
}

impl Spatial for Text {
	fn area(&self) -> Area { self.area }

	fn set_area(&mut self, area: Area) { self.area = area; }
}

impl Widget for Text {
	fn render(self, rect: teli_core::layout::Rect, buf: &mut teli_core::buffer::Buffer) {
		if self.needs_upgrade() {
			teli_widgets::paragraph::Paragraph::from(self).render(rect, buf);
		} else {
			self.inner.render(rect, buf);
		}
	}
}

impl Widget for &Text {
	fn render(self, rect: teli_core::layout::Rect, buf: &mut teli_core::buffer::Buffer) {
		if self.needs_upgrade() {
			teli_widgets::paragraph::Paragraph::from(self.clone()).render(rect, buf);
		} else {
			(&self.inner).render(rect, buf);
		}
	}
}

impl TryFrom<&AnyUserData> for Text {
	type Error = mlua::Error;

	fn try_from(value: &AnyUserData) -> Result<Self, Self::Error> {
		let inner = match value.type_id() {
			Some(t) if t == TypeId::of::<Self>() => return value.take(),
			Some(t) if t == TypeId::of::<Line>() => value.take::<Line>()?.inner.into(),
			Some(t) if t == TypeId::of::<Span>() => value.take::<Span>()?.0.into(),
			Some(t) if t == TypeId::of::<Error>() => value.take::<Error>()?.to_string().into(),
			_ => Err(EXPECTED.into_lua_err())?,
		};

		Ok(Self { inner, ..Default::default() })
	}
}

impl FromLua for Text {
	fn from_lua(value: Value, _: &Lua) -> mlua::Result<Self> {
		Ok(match value {
			Value::Table(tb) => Self::try_from(tb)?,
			Value::String(s) => Self { inner: s.to_string_lossy().into(), ..Default::default() },
			Value::UserData(ud) => Self::try_from(&ud)?,
			_ => Err(EXPECTED.into_lua_err())?,
		})
	}
}

impl UserData for Text {
	fn add_methods<M: UserDataMethods<Self>>(methods: &mut M) {
		crate::impl_area_method!(methods);
		crate::impl_style_method!(methods, inner.style);
		crate::impl_style_shorthands!(methods, inner.style);

		methods.add_function("align", |_, (ud, align): (AnyUserData, Align)| {
			ud.borrow_mut::<Self>()?.inner.alignment = Some(align.0);
			Ok(ud)
		});
		methods.add_function("wrap", |_, (ud, wrap): (AnyUserData, Wrap)| {
			ud.borrow_mut::<Self>()?.wrap = wrap;
			Ok(ud)
		});
		methods.add_function("scroll", |_, (ud, x, y): (AnyUserData, u16, u16)| {
			ud.borrow_mut::<Self>()?.scroll = teli_core::layout::Position { x, y };
			Ok(ud)
		});
		methods.add_method("max_width", |_, me, ()| {
			Ok(me.inner.lines.iter().take(me.area.size().height as usize).map(|l| l.width()).max())
		});
	}
}

pub(crate) fn convert_text(value: RatatuiText<'static>) -> teli_core::text::Text<'static> {
	teli_core::text::Text {
		alignment: value.alignment.map(convert_alignment),
		style: convert_style(value.style),
		lines: value.lines.into_iter().map(convert_line).collect(),
	}
}

pub fn convert_alignment(value: ratatui_core::layout::Alignment) -> teli_core::layout::Alignment {
	match value {
		ratatui_core::layout::Alignment::Left => teli_core::layout::Alignment::Left,
		ratatui_core::layout::Alignment::Center => teli_core::layout::Alignment::Center,
		ratatui_core::layout::Alignment::Right => teli_core::layout::Alignment::Right,
	}
}

pub fn convert_style(value: ratatui_core::style::Style) -> teli_core::style::Style {
	let mut style = teli_core::style::Style::default();
	if let Some(fg) = value.fg { style = style.fg(convert_color(fg)); }
	if let Some(bg) = value.bg { style = style.bg(convert_color(bg)); }
	if !value.add_modifier.is_empty() { style = style.add_modifier(convert_modifier(value.add_modifier)); }
	if !value.sub_modifier.is_empty() { style = style.remove_modifier(convert_modifier(value.sub_modifier)); }
	style
}

pub fn convert_modifier(value: ratatui_core::style::Modifier) -> teli_core::style::Modifier {
	let mut result = teli_core::style::Modifier::empty();
	if value.contains(ratatui_core::style::Modifier::BOLD) { result.insert(teli_core::style::Modifier::BOLD); }
	if value.contains(ratatui_core::style::Modifier::DIM) { result.insert(teli_core::style::Modifier::DIM); }
	if value.contains(ratatui_core::style::Modifier::ITALIC) { result.insert(teli_core::style::Modifier::ITALIC); }
	if value.contains(ratatui_core::style::Modifier::UNDERLINED) { result.insert(teli_core::style::Modifier::UNDERLINED); }
	if value.contains(ratatui_core::style::Modifier::SLOW_BLINK) { result.insert(teli_core::style::Modifier::SLOW_BLINK); }
	if value.contains(ratatui_core::style::Modifier::RAPID_BLINK) { result.insert(teli_core::style::Modifier::RAPID_BLINK); }
	if value.contains(ratatui_core::style::Modifier::REVERSED) { result.insert(teli_core::style::Modifier::REVERSED); }
	if value.contains(ratatui_core::style::Modifier::HIDDEN) { result.insert(teli_core::style::Modifier::HIDDEN); }
	if value.contains(ratatui_core::style::Modifier::CROSSED_OUT) { result.insert(teli_core::style::Modifier::CROSSED_OUT); }
	result
}

pub fn convert_color(value: ratatui_core::style::Color) -> teli_core::style::Color {
	match value {
		ratatui_core::style::Color::Reset => teli_core::style::Color::Reset,
		ratatui_core::style::Color::Black => teli_core::style::Color::Black,
		ratatui_core::style::Color::Red => teli_core::style::Color::Red,
		ratatui_core::style::Color::Green => teli_core::style::Color::Green,
		ratatui_core::style::Color::Yellow => teli_core::style::Color::Yellow,
		ratatui_core::style::Color::Blue => teli_core::style::Color::Blue,
		ratatui_core::style::Color::Magenta => teli_core::style::Color::Magenta,
		ratatui_core::style::Color::Cyan => teli_core::style::Color::Cyan,
		ratatui_core::style::Color::Gray => teli_core::style::Color::Gray,
		ratatui_core::style::Color::DarkGray => teli_core::style::Color::DarkGray,
		ratatui_core::style::Color::LightRed => teli_core::style::Color::LightRed,
		ratatui_core::style::Color::LightGreen => teli_core::style::Color::LightGreen,
		ratatui_core::style::Color::LightYellow => teli_core::style::Color::LightYellow,
		ratatui_core::style::Color::LightBlue => teli_core::style::Color::LightBlue,
		ratatui_core::style::Color::LightMagenta => teli_core::style::Color::LightMagenta,
		ratatui_core::style::Color::LightCyan => teli_core::style::Color::LightCyan,
		ratatui_core::style::Color::White => teli_core::style::Color::White,
		ratatui_core::style::Color::Indexed(v) => teli_core::style::Color::Indexed(v),
		ratatui_core::style::Color::Rgb(r, g, b) => teli_core::style::Color::Rgb(r, g, b),
	}
}

pub fn convert_line<'a>(value: RatatuiLine<'a>) -> teli_core::text::Line<'a> {
	teli_core::text::Line {
		style: convert_style(value.style),
		alignment: value.alignment.map(convert_alignment),
		spans: value.spans.into_iter().map(convert_span).collect(),
	}
}

pub fn convert_span<'a>(value: ratatui_core::text::Span<'a>) -> teli_core::text::Span<'a> {
	teli_core::text::Span::styled(value.content, convert_style(value.style))
}
