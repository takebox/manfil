use manfil_shared::{data::Data, scope::{Scope, ScopeLike}};
use manfil_shim::CompactString;

use crate::PluginJob;

#[derive(Clone, Debug)]
pub struct SyncJob {
	pub name:  CompactString,
	pub block: usize,
	pub args:  Vec<Data>,
	pub scope: Scope,
}

impl PluginJob for SyncJob {
	fn name(&self) -> &CompactString { &self.name }
}

impl ScopeLike for SyncJob {
	fn scope(&self) -> &Scope { &self.scope }
}
