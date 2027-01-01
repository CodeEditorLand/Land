//! # LibraryStore::Derived::Compact::Decision: why a database should or should not compact
//!
//! ## Contract
//!
//! - `Reason` is the closed set of scheduler verdicts: `Absent`,
//!   `Nothing_Reclaimable`, `Below_Reclaimable_Threshold`,
//!   `Below_Free_Page_Ratio`, `Write_Amplification_Too_High`,
//!   `Unchanged_Since_No_Op`, `Eligible`, `Compacted`, `No_Progress` and
//!   `Failed`; `Name()` is the stable tab-free token used by CLI and metrics
//!   lines.
//! - `Struct { Compact, Reason, Usage }`: `Compact` is true only for an
//!   eligible database; every other verdict names why freed pages stay in-file
//!   for redb reuse (or why a redb no-progress result was not repeated).
//! - `Decide(Usage, Policy, Suppressed)` MUST be pure: it applies the
//!   reclaimable floor, the free-page ratio floor and the write amplification
//!   cap in that order, then returns `Unchanged_Since_No_Op` when `Suppressed`
//!   is true and the measured usage already produced a redb no-progress result.
//!
//! ## Limits
//!
//! - Decisions use the estimated free bytes from `Usage`; a redb no-progress
//!   result is learned only after one eligible compaction attempt.

/// Why the scheduler chose a verdict for one database.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Reason {
	/// The database file does not exist.
	Absent,

	/// No free bytes are estimated as reclaimable.
	Nothing_Reclaimable,

	/// Reclaimable bytes are below the policy floor.
	Below_Reclaimable_Threshold,

	/// The free-page ratio is below the policy floor.
	Below_Free_Page_Ratio,

	/// Rewriting live pages costs more than the policy write amplification cap.
	Write_Amplification_Too_High,

	/// The same measured usage already produced a redb no-progress result.
	Unchanged_Since_No_Op,

	/// The thresholds passed and compaction is scheduled.
	Eligible,

	/// redb relocated pages or the file shrank.
	Compacted,

	/// redb reported no relocation progress and the file did not shrink.
	No_Progress,

	/// Opening or compacting the database failed.
	Failed,
}

impl Reason {
	/// Stable tab-free token naming this verdict.
	pub fn Name(&self) -> &'static str {
		match self {
			Reason::Absent => "absent",

			Reason::Nothing_Reclaimable => "nothing_reclaimable",

			Reason::Below_Reclaimable_Threshold => {
				"below_reclaimable_threshold"
			},

			Reason::Below_Free_Page_Ratio => "below_free_page_ratio",

			Reason::Write_Amplification_Too_High => {
				"write_amplification_too_high"
			},

			Reason::Unchanged_Since_No_Op => "unchanged_since_no_op",

			Reason::Eligible => "eligible",

			Reason::Compacted => "compacted",

			Reason::No_Progress => "no_progress",

			Reason::Failed => "failed",
		}
	}
}

/// One scheduler decision and the usage it was made from.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct CompactDecisionRow {
	/// Whether compaction should run.
	pub Compact: bool,

	/// Why this verdict was chosen.
	pub Reason: Reason,

	/// The measured usage the decision was made from.
	pub Usage: Usage::CompactUsage,
}

/// Apply the policy thresholds to one measured usage.
pub fn Decide(
	Usage: &Usage::CompactUsage,

	Policy: &Policy::CompactPolicy,

	Suppressed: bool,
) -> CompactDecisionRow {
	let Reason = if Usage.Reclaimable_Bytes == 0 {
		Reason::Nothing_Reclaimable
	} else if Usage.Reclaimable_Bytes < Policy.Minimum_Reclaimable_Bytes {
		Reason::Below_Reclaimable_Threshold
	} else if Usage.Free_Basis_Points.unwrap_or(0)
		< Policy.Minimum_Free_Basis_Points
	{
		Reason::Below_Free_Page_Ratio
	} else if Usage.Write_Amplification_Basis_Points.unwrap_or(u32::MAX)
		> Policy.Maximum_Write_Amplification_Basis_Points
	{
		Reason::Write_Amplification_Too_High
	} else if Suppressed {
		Reason::Unchanged_Since_No_Op
	} else {
		Reason::Eligible
	};

	CompactDecisionRow {
		Compact: Reason == Reason::Eligible,

		Reason,

		Usage: *Usage,
	}
}

use super::{Policy, Usage};
