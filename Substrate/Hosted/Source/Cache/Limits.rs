//! # Hosted::Cache::Limits::Limits: bounded lock wait and cache-growth limits
//!
//! ## Contract
//!
//! - `Default`: 2000 ms lock wait, 300000 ms stale lock, 300 s temp grace and
//!   refresh, 4096 entries, 30-day maximum age and 512 MiB maximum referenced
//!   bytes, tracing off.
//! - `From_Env(Prefix)`: reads the eight `{Prefix}_*` knobs described on
//!   `Hosted::Cache`; malformed values keep the default and zero disables the
//!   matching entry/age/size cap.
//!
//! ## Limits
//!
//! - Reads the process environment afresh; no value is cached.

use std::time::Duration;

const DEFAULT_LOCK_WAIT_MS: u64 = 2_000;

const DEFAULT_LOCK_STALE_MS: u64 = 300_000;

const DEFAULT_TEMP_GRACE_SECS: u64 = 300;

const DEFAULT_REFRESH_SECS: u64 = 300;

const DEFAULT_MAX_ENTRIES: usize = 4_096;

const DEFAULT_MAX_AGE_SECS: u64 = 30 * 24 * 60 * 60;

const DEFAULT_MAX_BYTES: u64 = 512 * 1024 * 1024;

/// Bounded lock wait and cache-growth limits for one cache context.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Limits {
	/// Longest wait for the cache lock before a commit is skipped.
	pub Lock_Wait: Duration,

	/// Age after which an existing lock file may be stolen.
	pub Lock_Stale: Duration,

	/// Age after which a leftover temp file may be removed.
	pub Temp_Grace: Duration,

	/// Minimum interval between last-used refreshes of one hit row.
	pub Refresh: Duration,

	/// Maximum number of manifest rows kept; `0` means unbounded.
	pub Max_Entries: usize,

	/// Maximum row age; `None` means no age eviction.
	pub Max_Age: Option<Duration>,

	/// Maximum total size of referenced files; `None` is unbounded.
	pub Max_Bytes: Option<u64>,

	/// Whether per-decision and collection traces print to stderr.
	pub Trace: bool,
}

impl Default for Limits {
	fn default() -> Self {
		Self {
			Lock_Wait: Duration::from_millis(DEFAULT_LOCK_WAIT_MS),

			Lock_Stale: Duration::from_millis(DEFAULT_LOCK_STALE_MS),

			Temp_Grace: Duration::from_secs(DEFAULT_TEMP_GRACE_SECS),

			Refresh: Duration::from_secs(DEFAULT_REFRESH_SECS),

			Max_Entries: DEFAULT_MAX_ENTRIES,

			Max_Age: Some(Duration::from_secs(DEFAULT_MAX_AGE_SECS)),

			Max_Bytes: Some(DEFAULT_MAX_BYTES),

			Trace: false,
		}
	}
}

impl Limits {
	/// Read the cache knobs for `Prefix` from the environment.
	pub fn From_Env(Prefix: &str) -> Self {
		let mut Out = Self::default();

		if let Some(Value) = Env_U64(&format!("{Prefix}_LOCK_MS")) {
			Out.Lock_Wait = Duration::from_millis(Value);
		}

		if let Some(Value) = Env_U64(&format!("{Prefix}_LOCK_STALE_MS")) {
			Out.Lock_Stale = Duration::from_millis(Value);
		}

		if let Some(Value) = Env_U64(&format!("{Prefix}_TEMP_GRACE_SECS")) {
			Out.Temp_Grace = Duration::from_secs(Value);
		}

		if let Some(Value) = Env_U64(&format!("{Prefix}_REFRESH_SECS")) {
			Out.Refresh = Duration::from_secs(Value);
		}

		if let Some(Value) = Env_U64(&format!("{Prefix}_MAX_ENTRIES")) {
			Out.Max_Entries = Value as usize;
		}

		if let Some(Value) = Env_U64(&format!("{Prefix}_MAX_AGE_SECS")) {
			Out.Max_Age = (Value > 0).then(|| Duration::from_secs(Value));
		}

		if let Some(Value) = Env_U64(&format!("{Prefix}_MAX_BYTES")) {
			Out.Max_Bytes = (Value > 0).then_some(Value);
		}

		Out.Trace =
			crate::Environment::Read::String(&format!("{Prefix}_TRACE"))
				.map(|Value| Value.trim() == "1")
				.unwrap_or(false);

		Out
	}
}

/// Parse one unsigned environment knob; unset or malformed is `None`.
fn Env_U64(Name: &str) -> Option<u64> {
	crate::Environment::Read::String(Name)?.trim().parse::<u64>().ok()
}
