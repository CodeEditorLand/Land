//! # Hosted::FactScan::Configuration: environment gate, location and bounds
//!
//! ## Contract
//!
//! - `Struct`: whether the cache is enabled, its directory (the Store-owned
//!   redb cache database lives below it), its byte budget (`0` disables
//!   pruning), the collector version every key carries, and the scan thread
//!   count (`0` = the process-wide rayon pool).
//! - `Resolve::Fn(Fallback_Directory, Version)` reads `LAND_FACT_CACHE` through
//!   the typed environment accessor (on by default; `0`, `false`, `off`, `no`
//!   or `disabled` disables), `LAND_FACT_CACHE_DIR`,
//!   `LAND_FACT_CACHE_MAX_BYTES` and `LAND_FACT_SCAN_THREADS` with safe
//!   defaults: on, the configured target's `fact-cache` directory, 512 MiB and
//!   the global rayon pool.
//! - `MUST` keep the cache outside the committed tree: the caller supplies the
//!   fallback build-output directory and `CARGO_TARGET_DIR/fact-cache` wins
//!   when that environment variable is set.
//!
//! ## Limits
//!
//! - Reads the process environment on every call; nothing is cached
//!   process-wide, so tests and embedders pass an explicit `Struct`.
//! - An invalid numeric override falls back to the default rather than refusing
//!   the scan.

pub mod Resolve;

/// Environment gate of the per-file scan cache.
pub const Gate_Env:&str = "LAND_FACT_CACHE";

/// Environment override of the cache directory.
pub const Directory_Env:&str = "LAND_FACT_CACHE_DIR";

/// Environment override of the cache byte budget.
pub const Max_Bytes_Env:&str = "LAND_FACT_CACHE_MAX_BYTES";

/// Environment override of the scan thread count.
pub const Threads_Env:&str = "LAND_FACT_SCAN_THREADS";

/// Default byte budget of the cache directory (512 MiB).
pub const Default_Max_Bytes:u64 = 512 * 1024 * 1024;

/// Upper bound on an explicit scan thread count.
pub const Max_Threads:usize = 64;

/// Configuration of one scan's per-file cache.
#[derive(Clone, Debug)]
pub struct Struct {
	/// Whether records are read and written.
	pub Enabled:bool,

	/// The cache directory (empty disables the cache).
	pub Directory:std::path::PathBuf,

	/// Byte budget enforced by the prune after a scan; `0` disables pruning.
	pub Max_Bytes:u64,

	/// The collector version every key and record carries.
	pub Version:String,

	/// Threads for the scan's rayon work; `0` uses the process-wide pool.
	pub Threads:usize,
}

impl Default for Struct {
	fn default() -> Self {
		Struct {
			Enabled:false,

			Directory:std::path::PathBuf::new(),

			Max_Bytes:Default_Max_Bytes,

			Version:String::new(),

			Threads:0,
		}
	}
}
