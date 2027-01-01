//! # Hosted::FactScan::Configuration: environment gate, location and bounds
//!
//! ## Contract
//!
//! - `FactScanConfigurationRow`: whether the cache is enabled, its directory
//!   (the Store-owned redb cache database lives below it), its byte budget (`0`
//!   disables pruning), the semantic version every key carries, the scan thread
//!   count (`0` = the process-wide rayon pool), and the bounded cache commit
//!   batch (`Batch_Records` records and `Batch_Bytes` record bytes; `0`
//!   disables that bound). The batch bounds keep the portable defaults so one
//!   held scan session commits its buffered records in bounded batches instead
//!   of one transaction per record.
//! - `Resolve::Fn(Fallback_Directory, Version)` reads `LAND_FACT_CACHE` through
//!   the typed environment accessor (on by default; `0`, `false`, `off`, `no`
//!   or `disabled` disables), `LAND_FACT_CACHE_DIR`,
//!   `LAND_FACT_CACHE_MAX_BYTES` and `LAND_FACT_SCAN_THREADS` with safe
//!   defaults: on, the configured target's `fact-cache` directory, 512 MiB, the
//!   global rayon pool and the portable commit batch bounds.
//! - `MUST` keep the cache outside the committed tree: the caller supplies the
//!   fallback build-output directory and `CARGO_TARGET_DIR/fact-cache` wins
//!   when that environment variable is set.
//!
//! ## Limits
//!
//! - Reads the process environment on every call; nothing is cached
//!   process-wide, so tests and embedders pass an explicit
//!   `FactScanConfigurationRow`.
//! - An invalid numeric override falls back to the default rather than refusing
//!   the scan.

pub mod Resolve;

/// Environment gate of the per-file scan cache.
pub const Gate_Env: &str = "LAND_FACT_CACHE";

/// Environment override of the cache directory.
pub const Directory_Env: &str = "LAND_FACT_CACHE_DIR";

/// Environment override of the cache byte budget.
pub const Max_Bytes_Env: &str = "LAND_FACT_CACHE_MAX_BYTES";

/// Environment override of the scan thread count.
pub const Threads_Env: &str = "LAND_FACT_SCAN_THREADS";

/// Default byte budget of the cache directory (512 MiB).
pub const Default_Max_Bytes: u64 = 512 * 1024 * 1024;

/// Default maximum records buffered by one cache session before it commits.
pub const Default_Batch_Records: usize = 256;

/// Default maximum buffered record bytes before one cache session commits
/// (4 MiB).
pub const Default_Batch_Bytes: usize = 4 * 1024 * 1024;

/// Upper bound on an explicit scan thread count.
pub const Max_Threads: usize = 64;

/// Configuration of one scan's per-file cache.
#[derive(Clone, Debug)]
pub struct FactScanConfigurationRow {
	/// Whether records are read and written.
	pub Enabled: bool,

	/// The cache directory (empty disables the cache).
	pub Directory: std::path::PathBuf,

	/// Byte budget enforced by the prune after a scan; `0` disables pruning.
	pub Max_Bytes: u64,

	/// Maximum buffered cache records before one commit; `0` disables the
	/// record-count bound.
	pub Batch_Records: usize,

	/// Maximum buffered cache record bytes before one commit; `0` disables
	/// the byte bound.
	pub Batch_Bytes: usize,

	/// The collector version every key and record carries.
	pub Version: String,

	/// Threads for the scan's rayon work; `0` uses the process-wide pool.
	pub Threads: usize,
}

impl Default for FactScanConfigurationRow {
	fn default() -> Self {
		FactScanConfigurationRow {
			Enabled: false,

			Directory: std::path::PathBuf::new(),

			Max_Bytes: Default_Max_Bytes,

			Batch_Records: Default_Batch_Records,

			Batch_Bytes: Default_Batch_Bytes,

			Version: String::new(),

			Threads: 0,
		}
	}
}
