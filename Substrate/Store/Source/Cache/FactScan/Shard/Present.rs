//! # LibraryStore::Cache::FactScan::Shard::Present: whether any shard database exists
//!
//! ## Contract
//!
//! - `Fn(<Configuration>) -> bool`: whether any
//!   `<Directory>/<shard>/records.redb` file exists; never creates a directory
//!   or database.
//!
//! ## Limits
//!
//! - Does not consult the legacy `<Directory>/records.redb` database; the
//!   caller runs `Migrate::Fn` when the legacy database must be adopted.

/// Whether any source-group shard database exists.
pub fn Fn(
	Configuration: &Hosted::FactScan::Configuration::FactScanConfigurationRow,
) -> bool {
	super::All::Fn()
		.into_iter()
		.any(|Shard| super::Path::Fn(Configuration, Shard).is_file())
}
