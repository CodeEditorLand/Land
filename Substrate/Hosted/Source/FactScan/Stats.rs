//! # Hosted::FactScan::Stats: typed counters and phase timings of one scan
//!
//! ## Contract
//!
//! - `FactScanStatsRow`: the scan's typed statistics: candidate files, outcome coverage
//!   (`Scanned`, `Skipped`), cache hits and misses (`Cached`, `Parsed`),
//!   optional pre-pass hits and parses (`Symbols_Cached`, `Symbols_Parsed`),
//!   bytes read and bytes served from the cache, cache writes/errors/pruned
//!   records, per-file index hits/misses/updates and manifest writes, removed
//!   and renamed index entries, unreferenced records collected by GC, whether
//!   the cache was enabled, whether the scan
//!   fell back to a read-only advisory cache session because another writer
//!   held the cache database, the thread count and the milliseconds of the
//!   read, pre-pass, collect and merge phases.
//! - `Line()`: one tab-free `key=value` line for a CLI (`scan\t...`).
//! - `MUST` be plain data (no clocks, no state): the scan fills it, callers
//!   read it, and it is never part of a committed manifest.
//!
//! ## Limits
//!
//! - Timings are wall-clock milliseconds of this run; they are diagnostics, not
//!   a determinism claim.
//! - `Cached` counts contribution hits; `Parsed` counts collector calls (cache
//!   misses, including files whose read failed).
//! - `Symbols_*` are optional producer-defined pre-pass counters; a producer
//!   without a pre-pass leaves them zero.

/// Typed counters and timings of one scan pass.
#[derive(Clone, Debug, Default, serde::Serialize, serde::Deserialize)]
pub struct FactScanStatsRow {

	/// Candidate files returned by the walk.
	pub Files:usize,

	/// Files read, parsed and collected (from the outcome).
	pub Scanned:usize,

	/// Files skipped because the read or parse failed (from the outcome).
	pub Skipped:usize,

	/// Contribution cache hits.
	pub Cached:usize,

	/// Files handed to the collector (contribution cache misses).
	pub Parsed:usize,

	/// Pre-pass cache hits.
	pub Symbols_Cached:usize,

	/// Files parsed for the pre-pass.
	pub Symbols_Parsed:usize,

	/// Bytes of candidate file text read in this run.
	pub Bytes_Read:u64,

	/// Bytes of candidate file text served from the contribution cache.
	pub Bytes_Cached:u64,

	/// New contribution and symbol cache records written in this run; per-file
	/// index records are counted by `Index_Updates` and the manifest by
	/// `Manifest_Writes`.
	pub Cache_Writes:usize,

	/// Cache open, writer-fallback, read, write or prune failures observed
	/// (never fatal).
	pub Cache_Errors:usize,

	/// Records removed by the bounded prune after the scan.
	pub Pruned:usize,

	/// Unreferenced current-generation cache records removed by the scan's
	/// garbage collection (after index/manifest updates and before the bounded
	/// prune); stale-generation and budget eviction stay counted by `Pruned`.
	#[serde(default)]
	pub Garbage_Collected:usize,

	/// Files whose matching per-file index entry let the scan reuse cached
	/// records without reading, hashing or parsing the file text.
	#[serde(default)]
	pub Index_Hits:usize,

	/// Files whose text was read and hashed because the per-file index entry
	/// was missing, corrupt or its size/modification time no longer matched.
	#[serde(default)]
	pub Index_Misses:usize,

	/// Per-file index records created or updated in this run.
	#[serde(default)]
	pub Index_Updates:usize,

	/// Indexed-path manifest records written in this run (`0` or `1`).
	#[serde(default)]
	pub Manifest_Writes:usize,

	/// Index entries removed because their path left the walk.
	#[serde(default)]
	pub Removed:usize,

	/// Removed index entries whose content hash reappeared at a new path
	/// (renames detected by content hash).
	#[serde(default)]
	pub Renamed:usize,

	/// Whether the contribution cache was enabled for this scan.
	pub Cache_Enabled:bool,

	/// Whether the scan fell back to a read-only advisory cache session
	/// because another writer held the cache database.
	#[serde(default)]
	pub Cache_Read_Only:bool,

	/// Threads the scan's rayon work used.
	pub Threads:usize,

	/// Milliseconds spent reading and hashing the candidate files.
	pub Read_Ms:u128,

	/// Milliseconds spent in the optional pre-pass.
	pub Symbols_Ms:u128,

	/// Milliseconds spent collecting (cache hits and misses).
	pub Collect_Ms:u128,

	/// Milliseconds spent merging the per-file results.
	pub Merge_Ms:u128,
}

impl FactScanStatsRow {

	/// One tab-free `key=value` line describing the scan.
	pub fn Line(&self) -> String {
		format!(
			"files={} scanned={} skipped={} cached={} parsed={} \
			 symbols_cached={} symbols_parsed={} bytes_read={} bytes_cached={} \
			 cache_writes={} cache_errors={} pruned={} cache={} \
			 cache_read_only={} threads={} \
			 read_ms={} symbols_ms={} collect_ms={} merge_ms={} \
			 index_hits={} index_misses={} index_updates={} \
			 manifest_writes={} removed={} renamed={} garbage_collected={}",
			self.Files,

			self.Scanned,

			self.Skipped,

			self.Cached,

			self.Parsed,

			self.Symbols_Cached,

			self.Symbols_Parsed,

			self.Bytes_Read,

			self.Bytes_Cached,

			self.Cache_Writes,

			self.Cache_Errors,

			self.Pruned,

			if self.Cache_Enabled { "on" } else { "off" },

			if self.Cache_Read_Only { "on" } else { "off" },

			self.Threads,

			self.Read_Ms,

			self.Symbols_Ms,

			self.Collect_Ms,

			self.Merge_Ms,

			self.Index_Hits,

			self.Index_Misses,

			self.Index_Updates,

			self.Manifest_Writes,

			self.Removed,

			self.Renamed,

			self.Garbage_Collected,
		)
	}
}
