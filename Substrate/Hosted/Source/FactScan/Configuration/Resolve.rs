//! # Hosted::FactScan::Configuration::Resolve: resolve cache settings from the environment
//!
//! ## Contract
//!
//! - `Fn(Fallback_Directory, Version) ->
//!   Configuration::FactScanConfigurationRow`: the cache is on unless
//!   `LAND_FACT_CACHE` names a false value (`0`, `false`, `off`, `no`,
//!   `disabled`); the gate default comes from the typed
//!   `Hosted::Environment::Typed::ReadLandFactCache` owner so the environment
//!   registry and the resolver share one default. `LAND_FACT_CACHE_DIR`
//!   overrides the directory; `LAND_FACT_CACHE_MAX_BYTES` overrides the byte
//!   budget; `LAND_FACT_SCAN_THREADS` sets the scan thread count (clamped
//!   `1..=64`, `0` or invalid = the global rayon pool); the commit batch bounds
//!   keep the Hosted defaults (`Default_Batch_Records` and
//!   `Default_Batch_Bytes`).
//! - `MUST` default the directory to `$CARGO_TARGET_DIR/fact-cache` when that
//!   variable is set, else `Fallback_Directory` (the caller's build-output
//!   `fact-cache` directory holding the Store-owned redb cache database).
//!
//! ## Limits
//!
//! - Invalid numeric overrides fall back to the defaults.
//! - Reads the environment afresh; no value is cached process-wide.

use std::path::{Path, PathBuf};

/// Resolve the cache configuration from the environment.
pub fn Fn(
	Fallback_Directory: &Path,

	Version: &str,
) -> super::FactScanConfigurationRow {
	let Enabled = crate::Environment::Typed::ReadLandFactCache();

	let Directory = crate::Environment::Read::OS(super::Directory_Env)
		.filter(|Each| !Each.is_empty())
		.map(PathBuf::from)
		.unwrap_or_else(|| Default_Directory(Fallback_Directory));

	let Max_Bytes = crate::Environment::Read::String(super::Max_Bytes_Env)
		.and_then(|Value| Value.trim().parse::<u64>().ok())
		.unwrap_or(super::Default_Max_Bytes);

	let Threads = crate::Environment::Read::String(super::Threads_Env)
		.and_then(|Value| Value.trim().parse::<usize>().ok())
		.filter(|Each| *Each > 0)
		.map(|Each| Each.min(super::Max_Threads))
		.unwrap_or(0);

	super::FactScanConfigurationRow {
		Enabled,

		Directory,

		Max_Bytes,

		Batch_Records: super::Default_Batch_Records,

		Batch_Bytes: super::Default_Batch_Bytes,

		Version: Version.to_string(),

		Threads,
	}
}

/// The default cache directory under the configured target.
fn Default_Directory(Fallback: &Path) -> PathBuf {
	if let Some(Target) = crate::Environment::Read::OS("CARGO_TARGET_DIR")
		.filter(|Each| !Each.is_empty())
	{
		return PathBuf::from(Target).join("fact-cache");
	}

	Fallback.to_path_buf()
}
