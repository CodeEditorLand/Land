//! # LibraryStore::Derived::Compact::Evaluate: read-only compaction scheduling decision
//!
//! ## Contract
//!
//! - `Fn(<Store>, <Policy>) -> Result<Decision::CompactDecisionRow, String>`:
//!   an absent store is `Ok(Reason::Absent)` and creates nothing; an existing
//!   store is measured through `Measure::Fn` (one empty aborted write
//!   transaction for redb's `DatabaseStats`, never a commit) and decided with
//!   `Decision::Decide` and the process-local no-op suppression state from
//!   `Metrics::Suppressed`.
//! - `MUST NOT` compact or change any row; the decision is pure after the
//!   measurement.
//!
//! ## Limits
//!
//! - A redb no-progress result is remembered per path and measured usage; a
//!   changed file length, page size or allocated page count clears it.

/// Decide whether one database should compact under `Policy`.
pub fn Fn(
	Store: &Path,

	Policy: &Policy::CompactPolicy,
) -> Result<Decision::CompactDecisionRow, String> {
	if !Store.is_file() {
		return Ok(Decision::CompactDecisionRow {
			Compact: false,

			Reason: Reason::Absent,

			Usage: Usage::CompactUsage::default(),
		});
	}

	let Usage = Measure::Fn(Store)?;

	let Suppressed = Metrics::Suppressed(Store, &Usage);

	Ok(Decision::Decide(&Usage, Policy, Suppressed))
}

use std::path::Path;

use super::{Decision, Decision::Reason, Measure, Metrics, Policy, Usage};
