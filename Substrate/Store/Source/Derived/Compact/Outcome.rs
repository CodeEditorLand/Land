//! # LibraryStore::Derived::Compact::Outcome: one scheduler evaluation and its result
//!
//! ## Contract
//!
//! - `CompactOutcomeRow`: the database path, caller label (store, fact-cache or a shard
//!   name), final `Reason`, whether compaction made progress (`Compacted`), the
//!   measured `Reclaimed_Bytes` and the before/after usage.
//! - `Compacted` MUST be true when redb relocated or packed pages or the
//!   measured file length shrank; a redb `Ok(false)` result with a shrunken
//!   file is still progress, while `No_Progress` means neither happened.
//! - `Reclaimed_Bytes` MUST be the measured file-length decrease; a compaction
//!   that moved pages without shrinking reports zero.
//! - `Line()` renders one tab-free `key=value` line naming the path, label,
//!   reason, progress flag, reclaimed bytes and the before usage.
//!
//! ## Limits
//!
//! - Observability only; the outcome is never persisted in the store.

/// One scheduler evaluation and its result.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct CompactOutcomeRow {

	/// Database path as given to the scheduler.
	pub Path:String,

	/// Caller label (for example `store`, `fact-cache` or a shard name).
	pub Label:String,

	/// Final verdict of this evaluation.
	pub Reason:Reason,

	/// Whether compaction made progress (redb moved pages or the file shrank).
	pub Compacted:bool,

	/// Measured file-length decrease in bytes.
	pub Reclaimed_Bytes:u64,

	/// Usage measured before the decision.
	pub Before:Usage::CompactUsage,

	/// Usage measured after an eligible compaction ran.
	pub After:Option<Usage::CompactUsage>,
}

impl CompactOutcomeRow {

	/// One tab-free `key=value` line describing this evaluation.
	pub fn Line(&self) -> String {
		format!(
			"compaction path={} label={} reason={} compacted={} reclaimed_bytes={} {}",

			self.Path.replace('\t', " "),

			self.Label.replace('\t', " "),

			self.Reason.Name(),

			if self.Compacted { "true" } else { "false" },

			self.Reclaimed_Bytes,

			self.Before.Line(),
		)
	}
}

use super::{Decision::Reason, Usage};
