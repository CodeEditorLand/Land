//! # Hosted::FactScan::Configuration::Resolve: resolve cache settings from the environment
//!
//! ## Contract
//!
//! - `Fn(Fallback_Directory, Version) -> Configuration::Struct`: the cache is
//!   off unless `LAND_FACT_CACHE` is truthy; `LAND_FACT_CACHE_DIR` overrides
//!   the directory; `LAND_FACT_CACHE_MAX_BYTES` overrides the byte budget;
//!   `LAND_FACT_SCAN_THREADS` sets the scan thread count (clamped `1..=64`, `0`
//!   or invalid = the global rayon pool).
//! - `MUST` default the directory to `$CARGO_TARGET_DIR/fact-cache` when that
//!   variable is set, else `Fallback_Directory` (the caller's build-output
//!   `fact-cache` directory).
//!
//! ## Limits
//!
//! - Invalid numeric overrides fall back to the defaults.
//! - Reads the environment afresh; no value is cached process-wide.

use std::path::{Path, PathBuf};

/// Resolve the cache configuration from the environment.
pub fn Fn(Fallback_Directory:&Path, Version:&str) -> super::Struct {
	let Enabled =
		std::env::var(super::Gate_Env).ok().is_some_and(|Value| Truthy(&Value));

	let Directory = std::env::var_os(super::Directory_Env)
		.filter(|Each| !Each.is_empty())
		.map(PathBuf::from)
		.unwrap_or_else(|| Default_Directory(Fallback_Directory));

	let Max_Bytes = std::env::var(super::Max_Bytes_Env)
		.ok()
		.and_then(|Value| Value.trim().parse::<u64>().ok())
		.unwrap_or(super::Default_Max_Bytes);

	let Threads = std::env::var(super::Threads_Env)
		.ok()
		.and_then(|Value| Value.trim().parse::<usize>().ok())
		.filter(|Each| *Each > 0)
		.map(|Each| Each.min(super::Max_Threads))
		.unwrap_or(0);

	super::Struct {
		Enabled,

		Directory,

		Max_Bytes,

		Version:Version.to_string(),

		Threads,
	}
}

/// The truthy spellings of the gate.
fn Truthy(Value:&str) -> bool {
	matches!(
		Value.trim().to_ascii_lowercase().as_str(),
		"1" | "true" | "on" | "yes" | "enabled"
	)
}

/// The default cache directory under the configured target.
fn Default_Directory(Fallback:&Path) -> PathBuf {
	if let Some(Target) =
		std::env::var_os("CARGO_TARGET_DIR").filter(|Each| !Each.is_empty())
	{
		return PathBuf::from(Target).join("fact-cache");
	}

	Fallback.to_path_buf()
}
