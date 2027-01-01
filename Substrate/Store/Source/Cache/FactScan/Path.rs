//! # LibraryStore::Cache::FactScan::Path: where the fact-scan cache database lives
//!
//! ## Contract
//!
//! - `Fn(<Configuration>) -> PathBuf`:
//!   `<Configuration.Directory>/records.redb`.
//!
//! ## Limits
//!
//! - The directory itself is configured by the caller
//!   (`Hosted::FactScan::Configuration::Struct`); this owner only names the
//!   database file below it.

/// The cache database file name below the configured cache directory.
pub const Database_File: &str = "records.redb";

/// The cache database path for the given configuration.
pub fn Fn(
	Configuration: &Hosted::FactScan::Configuration::FactScanConfigurationRow,
) -> std::path::PathBuf {
	Configuration.Directory.join(Database_File)
}
