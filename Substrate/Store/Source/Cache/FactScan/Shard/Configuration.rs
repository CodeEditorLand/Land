//! # LibraryStore::Cache::FactScan::Shard::Configuration: one shard's configuration view
//!
//! ## Contract
//!
//! - `Fn(<Configuration>, <Shard>) -> Configuration::Struct`: clones the caller
//!   configuration and sets `Directory` to `Shard::Directory::Fn`, keeping
//!   every bound, version and gate unchanged so existing single-shard owners
//!   operate on that shard database.
//!
//! ## Limits
//!
//! - Never changes `Enabled`, `Max_Bytes`, batch bounds, `Version` or
//!   `Threads`.

/// The caller configuration scoped to one source-group shard.
pub fn Fn(
	Configuration: &Hosted::FactScan::Configuration::FactScanConfigurationRow,

	Shard: super::FactScanShard,
) -> Hosted::FactScan::Configuration::FactScanConfigurationRow {
	let mut Shard_Configuration = Configuration.clone();

	Shard_Configuration.Directory = super::Directory::Fn(Configuration, Shard);

	Shard_Configuration
}
