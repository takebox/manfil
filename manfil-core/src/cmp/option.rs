use manfil_macro::impl_data_any;
use manfil_shared::{id::Id, strand::StrandBuf};
use manfil_widgets::cmp::{CmpItem, CmpKey};

#[derive(Clone, Debug)]
pub struct CmpOpt {
	pub cache:     Option<Vec<CmpItem>>,
	pub cache_key: CmpKey,
	pub word:      StrandBuf,
	pub ticket:    Id,
}

impl_data_any!(CmpOpt);
