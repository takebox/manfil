use serde::Deserialize;
use manfil_fs::splatter::Splatter;
use manfil_shared::{NonEmptyString, id::Id};
use manfil_shim::StrExt;

use crate::{Platform, plugin::opener_rule_id};

#[derive(Clone, Debug, Deserialize, Eq, Hash, Ord, PartialEq, PartialOrd)]
pub struct OpenerRule {
	#[serde(skip, default = "opener_rule_id")]
	pub(crate) id:    Id,
	pub run:          NonEmptyString,
	#[serde(default)]
	pub block:        bool,
	#[serde(default)]
	pub orphan:       bool,
	#[serde(default)]
	pub(crate) desc:  String,
	#[serde(default)]
	pub(crate) r#for: Platform,
	#[serde(skip)]
	pub spread:       bool,
}

impl OpenerRule {
	pub fn desc(&self) -> String {
		self
			.desc
			.non_empty()
			.or_else(|| self.run.split_whitespace().next())
			.unwrap_or_default()
			.to_owned()
	}

	pub(crate) fn fill(&mut self) -> anyhow::Result<()> {
		self.spread = Splatter::<()>::spread(&self.run)?;
		Ok(())
	}
}
