use mlua::Table;
use manfil_binding::elements::Rect;
use manfil_fs::file::FileRef;
use manfil_macro::impl_data_any;
use manfil_shared::{id::Id, scope::{Scope, ScopeLike, ScopeRef}, url::{UrlBuf, UrlLike}};
use manfil_widgets::Renderable;

#[derive(Clone, Debug, Default)]
pub struct PreviewLock {
	pub url:        UrlBuf,
	pub(crate) sig: Id,
	pub scope:      Scope,

	pub skip: usize,
	pub area: Rect,
	pub data: Vec<Renderable>,
}

impl_data_any!(PreviewLock);

impl TryFrom<Table> for PreviewLock {
	type Error = mlua::Error;

	fn try_from(t: Table) -> Result<Self, Self::Error> {
		let file: FileRef = t.raw_get("file")?;
		file.borrow(|f| {
			Ok(Self {
				url:   f.to_url(),
				sig:   t.raw_get("sig")?,
				scope: t.raw_get::<ScopeRef>("scope")?.to_scope(),

				skip: t.raw_get("skip")?,
				area: t.raw_get("area")?,
				data: Default::default(),
			})
		})
	}
}

impl ScopeLike for PreviewLock {
	fn scope(&self) -> &Scope { &self.scope }
}
