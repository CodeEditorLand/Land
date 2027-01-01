//! # LibraryStore::Cache::FactScan::Shard::Directory: one shard's cache directory
//!
//! ## Contract
//!
//! - `Fn(<Configuration>, <Shard>) -> PathBuf`:
//!   `<Configuration.Directory>/<Shard.Name()>`.
//!
//! ## Limits
//!
//! - The directory itself is created by the shard session open, never by this
//!   path owner.

/// The cache directory of one source-group shard.
pub fn Fn(
	Configuration: &Hosted::FactScan::Configuration::FactScanConfigurationRow,

	Shard: super::FactScanShard,
) -> std::path::PathBuf {
	Configuration.Directory.join(Shard.Name())
}
