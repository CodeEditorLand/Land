//! # LibraryStore::Cache::FactScan::Shard::Report: last scheduler verdict per shard database
//!
//! ## Contract
//!
//! - `Fn(<Configuration>, <Shard>) -> Option<Outcome::Struct>`: the last
//!   compaction scheduler outcome recorded for that shard database path, naming
//!   why it was or was not compacted; disabled, empty or unevaluated is `None`.
//! - `All(<Configuration>) -> Vec<(Enum, Outcome::Struct)>`: every shard path
//!   that has a recorded verdict, in `All::Fn` order.
//!
//! ## Limits
//!
//! - Process-local observability only; a fresh process reports no outcomes
//!   until the scheduler evaluates a shard database.

/// The last scheduler outcome for one shard database.
pub fn Fn(
	Configuration: &Hosted::FactScan::Configuration::FactScanConfigurationRow,

	Shard: super::FactScanShard,
) -> Option<crate::Derived::Compact::Outcome::CompactOutcomeRow> {
	if !Configuration.Enabled || Configuration.Directory.as_os_str().is_empty()
	{
		return None;
	}

	let Shard_Configuration = super::Configuration::Fn(Configuration, Shard);

	let Path = super::super::Path::Fn(&Shard_Configuration);

	crate::Derived::Compact::Metrics::Last(&Path)
}

/// Every shard database that has a recorded scheduler verdict.
pub fn All(
	Configuration: &Hosted::FactScan::Configuration::FactScanConfigurationRow,
) -> Vec<(
	super::FactScanShard,
	crate::Derived::Compact::Outcome::CompactOutcomeRow,
)> {
	super::All::Fn()
		.into_iter()
		.filter_map(|Shard| Fn(Configuration, Shard).map(|Each| (Shard, Each)))
		.collect()
}
