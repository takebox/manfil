use manfil_shared::scope::ScopeLike;
use manfil_shim::CompactString;

pub trait PluginJob: ScopeLike {
	fn name(&self) -> &CompactString;
}
