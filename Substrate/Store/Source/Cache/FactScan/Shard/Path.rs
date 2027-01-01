//! # LibraryStore::Cache::FactScan::Shard::Path: where one shard database lives
//!
//! ## Contract
//!
//! - `Fn(<Configuration>, <Shard>) -> PathBuf`:
//!   `<Configuration.Directory>/<Shard.Name()>/records.redb`.
//!
//! ## Limits
//!
//! - The database file name is the existing `FactScan::Path::Database_File`;
//!   the shard database keeps the one `Cache::FactScan` table name.

/// The database path of one source-group shard.
pub fn Fn(
	Configuration: &Hosted::FactScan::Configuration::FactScanConfigurationRow,

	Shard: super::FactScanShard,
) -> std::path::PathBuf {
	super::Directory::Fn(Configuration, Shard)
		.join(super::super::Path::Database_File)
}
