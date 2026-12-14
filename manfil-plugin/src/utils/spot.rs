use mlua::{AnyUserData, Function, Lua, Table};
use manfil_binding::elements::{Edge, Spatial};
use manfil_config::THEME;
use manfil_core::spot::SpotLock;
use manfil_proxy::MgrProxy;
use manfil_widgets::Renderable;

use super::Utils;

impl Utils {
	pub(super) fn spot_table(lua: &Lua) -> mlua::Result<Function> {
		lua.create_function(|_, (t, table): (mlua::Table, AnyUserData)| {
			let mut lock = SpotLock::try_from(t)?;
			let mut table = manfil_binding::elements::Table::try_from(&table)?;

			let area = table.area();
			table.set_area(area.padding(teli_widgets::block::Padding::uniform(1)));

			lock.data = vec![
				Renderable::Clear(Default::default()).with_area(area),
				Renderable::Border(manfil_binding::elements::Border {
					area,
					edge: Edge(teli_widgets::borders::Borders::ALL),
					set: THEME.spot.border_set.load().into(),
					style: THEME.spot.border.get().into(),
					merge: Default::default(),
					titles: vec![(
						teli_widgets::block::TitlePosition::Top,
						teli_core::text::Line::raw("Spot").centered().style(THEME.spot.title.get()),
					)],
				}),
				Renderable::Table(Box::new(table)),
			];
			MgrProxy::update_spotted(lock);

			Ok(())
		})
	}

	pub(super) fn spot_widgets(lua: &Lua) -> mlua::Result<Function> {
		lua.create_function(|_, (t, widgets): (Table, Vec<Renderable>)| {
			let mut lock = SpotLock::try_from(t)?;
			lock.data = widgets;

			MgrProxy::update_spotted(lock);
			Ok(())
		})
	}
}
