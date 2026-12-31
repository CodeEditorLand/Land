//! # LibraryStore::Test::Cache: typed redb fact-scan cache records
//!
//! ## Contract
//!
//! - `Record::Encode`/`Decode` round-trip the typed binary envelope, reject a
//!   foreign schema, a key mismatch, trailing bytes and corrupt bytes as a
//!   miss, and refuse an empty key on encode.
//! - `Session::Write` returns `Ok(true)` for a new or healed record and
//!   `Ok(false)` for identical stored record bytes; `Read` misses on corrupt or
//!   foreign records; `Count`/`Keys` reflect stored rows.
//! - Buffered writes are visible to the session before commit, are committed
//!   together when the configured record or byte batch bound is reached, on
//!   `Flush`, on `Prune`/`Clear`/`Count`/`Keys` and when the session drops; an
//!   identical buffered write is a no-op, healing replaces the buffered record
//!   and a failed commit discards the uncommitted batch.
//! - `Session::Remove` buffers a removal in the same bounded batch: it returns
//!   `Ok(true)` for a buffered or stored record and `Ok(false)` for an absent
//!   key or read-only advisory session, a pending removal reads as a miss,
//!   commits on `Flush` (counted with writes) and obeys the batch bound; a
//!   later write cancels a pending removal.
//! - `Session::Collect_Garbage` removes valid current-generation records whose
//!   key is not in the live-key set in bounded chunks, honours `Limit` for
//!   partial/resumable GC, leaves live, stale-generation, raw and swapped
//!   records untouched, and is a no-op on an empty keep set or read-only
//!   advisory session; the stateless leaf removes unreferenced records and
//!   creates nothing for an absent database or empty keep set.
//! - A strict `Session::Open` preserves single-writer ownership; the
//!   scan-facing `Session::Open_Advisory` falls back to a read-only session
//!   over the existing database when the writer is refused, reusing stored
//!   records, skipping writes and prune, and following later writer commits.
//! - `Prune` removes stale-generation records (envelope `Version` different
//!   from the configuration `Version`) before applying the budget, then removes
//!   the oldest remaining records (stored write timestamp, key as tie-break)
//!   until the record bytes fit the budget; `Clear` removes every record; both
//!   return `Ok(0)` and create nothing when the database is absent.
//! - `Compact` and the stateless `Prune`/`Clear` leaves reclaim freed database
//!   pages after the session is dropped, so the on-disk cache file shrinks with
//!   the retained records; the compaction scheduler skips below-threshold and
//!   no-op compactions (file unchanged, per-path verdict recorded) while large
//!   removals still reclaim pages.
//! - Parallel workers share one `Session` writer handle; their writes buffer in
//!   the shared bounded batch, commit together and every record reads back.
//! - The cache directory holds only the Store-owned `records.redb` database: no
//!   JSON or temporary record files.
//!
//! ## Limits
//!
//! - Scratch directories live under the OS temp dir and are removed by each
//!   leaf; no test touches the committed store.

#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]
#![allow(
	non_snake_case,
	non_camel_case_types,
	non_upper_case_globals,
	dead_code,
	unused_imports,
	unused_variables,
	unused_assignments,
	unused_mut,
	clippy::single_match,
	clippy::collapsible_match,
	clippy::match_like_matches_macro,
	clippy::needless_match,
	clippy::question_mark,
	clippy::tabs_in_doc_comments,
	clippy::unnecessary_lazy_evaluations
)]

#[path = "Cache/Record_Codec.rs"]
pub mod Record_Codec;

#[path = "Cache/Session_Read_Write_Heal.rs"]
pub mod Session_Read_Write_Heal;

#[path = "Cache/Prune_Oldest_First.rs"]
pub mod Prune_Oldest_First;

#[path = "Cache/Prune_Stale_Generation.rs"]
pub mod Prune_Stale_Generation;

#[path = "Cache/Parallel_Workers_Share_Session.rs"]
pub mod Parallel_Workers_Share_Session;

#[path = "Cache/Batch_Commit_And_Flush.rs"]
pub mod Batch_Commit_And_Flush;

#[path = "Cache/Advisory_Read_Only_Fallback.rs"]
pub mod Advisory_Read_Only_Fallback;

#[path = "Cache/Prune_Reclaims_Space.rs"]
pub mod Prune_Reclaims_Space;

#[path = "Cache/Compact_Skips_No_Op.rs"]
pub mod Compact_Skips_No_Op;

#[path = "Cache/Shard_Session.rs"]
pub mod Shard_Session;

#[path = "Cache/Shard_Migration.rs"]
pub mod Shard_Migration;

#[path = "Cache/Shard_Metrics.rs"]
pub mod Shard_Metrics;

#[path = "Cache/Session_Remove.rs"]
pub mod Session_Remove;

#[path = "Cache/Garbage_Collect.rs"]
pub mod Garbage_Collect;

/// Build one test cache record envelope for `Key`.
pub fn Build_Envelope(
	Key: &str,
) -> LibraryStore::Cache::FactScan::Record::Envelope {
	LibraryStore::Cache::FactScan::Record::Envelope {
		Schema: Hosted::FactScan::Schema.to_string(),

		Key: Key.to_string(),

		Version: String::from("store-factscan-test/1"),

		Relative: String::from("vs/a.ts"),

		Content_SHA256: String::from("content-sha"),

		Kinds_SHA256: String::from("kinds-sha"),

		Enums_SHA256: String::from("enums-sha"),

		Payload: b"payload".to_vec(),
	}
}
