//! # Hosted::Scan::Metrics: process-local scanner cache decision counters
//!
//! ## Contract
//!
//! - `Counters`: one fixed atomic counter set for the shared scan cache:
//!   per-file digest/text/parsed process hits and misses, persistent parsed
//!   hits/misses/writes/errors and directory process/persistent hits/misses/
//!   writes/errors, and bounded GC runs, evicted records, kept records and GC
//!   errors.
//! - `Shared() -> &'static Counters`: the one process-global counter instance
//!   every `Hosted::Scan` leaf records into.
//! - `Snapshot() -> Snapshot`: plain-data copy of every counter.
//! - `Snapshot::Line() -> String`: one tab-free `key=value` diagnostic line
//!   (`scan_cache ...`) for CLI/telemetry consumers.
//! - `Reset()`: zero every counter (tests and explicit diagnostics).
//! - `MUST` never block: every increment is a relaxed atomic add.
//!
//! ## Limits
//!
//! - Process-local only; counters are not persisted or shared across processes.
//! - Relaxed atomics: snapshots are approximate under concurrent scans.

use std::sync::{
	OnceLock,
	atomic::{AtomicU64, Ordering},
};

/// Atomic scanner cache counters.
#[derive(Default)]
pub struct Counters {
	pub File_Hits: AtomicU64,

	pub File_Misses: AtomicU64,

	pub Text_Hits: AtomicU64,

	pub Text_Misses: AtomicU64,

	pub Parsed_Hits: AtomicU64,

	pub Parsed_Misses: AtomicU64,

	pub Parsed_Persisted_Hits: AtomicU64,

	pub Parsed_Persisted_Misses: AtomicU64,

	pub Parsed_Writes: AtomicU64,

	pub Parsed_Errors: AtomicU64,

	pub Directory_Hits: AtomicU64,

	pub Directory_Misses: AtomicU64,

	pub Directory_Persisted_Hits: AtomicU64,

	pub Directory_Persisted_Misses: AtomicU64,

	pub Directory_Writes: AtomicU64,

	pub Directory_Errors: AtomicU64,

	pub Gc_Runs: AtomicU64,

	pub Gc_Removed: AtomicU64,

	pub Gc_Kept: AtomicU64,

	pub Gc_Errors: AtomicU64,
}

/// Plain-data view of the scanner cache counters.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Snapshot {
	pub File_Hits: u64,

	pub File_Misses: u64,

	pub Text_Hits: u64,

	pub Text_Misses: u64,

	pub Parsed_Hits: u64,

	pub Parsed_Misses: u64,

	pub Parsed_Persisted_Hits: u64,

	pub Parsed_Persisted_Misses: u64,

	pub Parsed_Writes: u64,

	pub Parsed_Errors: u64,

	pub Directory_Hits: u64,

	pub Directory_Misses: u64,

	pub Directory_Persisted_Hits: u64,

	pub Directory_Persisted_Misses: u64,

	pub Directory_Writes: u64,

	pub Directory_Errors: u64,

	pub Gc_Runs: u64,

	pub Gc_Removed: u64,

	pub Gc_Kept: u64,

	pub Gc_Errors: u64,
}

impl Snapshot {
	/// One tab-free `key=value` diagnostic line.
	pub fn Line(&self) -> String {
		format!(
			"scan_cache file_hits={} file_misses={} text_hits={} text_misses={} \
			 parsed_hits={} parsed_misses={} parsed_persisted_hits={} \
			 parsed_persisted_misses={} parsed_writes={} parsed_errors={} \
			 directory_hits={} directory_misses={} directory_persisted_hits={} \
			 directory_persisted_misses={} directory_writes={} \
			 directory_errors={} gc_runs={} gc_removed={} gc_kept={} \
			 gc_errors={}",
			self.File_Hits,
			self.File_Misses,
			self.Text_Hits,
			self.Text_Misses,
			self.Parsed_Hits,
			self.Parsed_Misses,
			self.Parsed_Persisted_Hits,
			self.Parsed_Persisted_Misses,
			self.Parsed_Writes,
			self.Parsed_Errors,
			self.Directory_Hits,
			self.Directory_Misses,
			self.Directory_Persisted_Hits,
			self.Directory_Persisted_Misses,
			self.Directory_Writes,
			self.Directory_Errors,
			self.Gc_Runs,
			self.Gc_Removed,
			self.Gc_Kept,
			self.Gc_Errors,
		)
	}
}

/// The one process-global scanner cache counters.
pub fn Shared() -> &'static Counters {
	static COUNTERS: OnceLock<Counters> = OnceLock::new();

	COUNTERS.get_or_init(Counters::default)
}

/// Copy every counter.
pub fn Snapshot() -> Snapshot {
	let Counters = Shared();

	Snapshot {
		File_Hits: Counters.File_Hits.load(Ordering::Relaxed),

		File_Misses: Counters.File_Misses.load(Ordering::Relaxed),

		Text_Hits: Counters.Text_Hits.load(Ordering::Relaxed),

		Text_Misses: Counters.Text_Misses.load(Ordering::Relaxed),

		Parsed_Hits: Counters.Parsed_Hits.load(Ordering::Relaxed),

		Parsed_Misses: Counters.Parsed_Misses.load(Ordering::Relaxed),

		Parsed_Persisted_Hits: Counters
			.Parsed_Persisted_Hits
			.load(Ordering::Relaxed),

		Parsed_Persisted_Misses: Counters
			.Parsed_Persisted_Misses
			.load(Ordering::Relaxed),

		Parsed_Writes: Counters.Parsed_Writes.load(Ordering::Relaxed),

		Parsed_Errors: Counters.Parsed_Errors.load(Ordering::Relaxed),

		Directory_Hits: Counters.Directory_Hits.load(Ordering::Relaxed),

		Directory_Misses: Counters.Directory_Misses.load(Ordering::Relaxed),

		Directory_Persisted_Hits: Counters
			.Directory_Persisted_Hits
			.load(Ordering::Relaxed),

		Directory_Persisted_Misses: Counters
			.Directory_Persisted_Misses
			.load(Ordering::Relaxed),

		Directory_Writes: Counters.Directory_Writes.load(Ordering::Relaxed),

		Directory_Errors: Counters.Directory_Errors.load(Ordering::Relaxed),

		Gc_Runs: Counters.Gc_Runs.load(Ordering::Relaxed),

		Gc_Removed: Counters.Gc_Removed.load(Ordering::Relaxed),

		Gc_Kept: Counters.Gc_Kept.load(Ordering::Relaxed),

		Gc_Errors: Counters.Gc_Errors.load(Ordering::Relaxed),
	}
}

/// One tab-free diagnostic line of the current counters.
pub fn Line() -> String { Snapshot().Line() }

/// Zero every counter.
pub fn Reset() {
	let Counters = Shared();

	for Counter in [
		&Counters.File_Hits,
		&Counters.File_Misses,
		&Counters.Text_Hits,
		&Counters.Text_Misses,
		&Counters.Parsed_Hits,
		&Counters.Parsed_Misses,
		&Counters.Parsed_Persisted_Hits,
		&Counters.Parsed_Persisted_Misses,
		&Counters.Parsed_Writes,
		&Counters.Parsed_Errors,
		&Counters.Directory_Hits,
		&Counters.Directory_Misses,
		&Counters.Directory_Persisted_Hits,
		&Counters.Directory_Persisted_Misses,
		&Counters.Directory_Writes,
		&Counters.Directory_Errors,
		&Counters.Gc_Runs,
		&Counters.Gc_Removed,
		&Counters.Gc_Kept,
		&Counters.Gc_Errors,
	] {
		Counter.store(0, Ordering::Relaxed);
	}
}
