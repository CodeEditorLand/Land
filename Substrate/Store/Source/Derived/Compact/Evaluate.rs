//! # LibraryStore::Derived::Compact::Evaluate: read-only compaction scheduling decision
//!
//! ## Contract
//!
//! - `Fn(<Store>, <Policy>) -> Result<Decision::Struct, String>`: an absent
//!   store is `Ok(Reason::Absent)` and creates nothing; an existing store is
//!   measured read-only and decided with `Decision::Decide` and the
//!   process-local no-op suppression state from `Metrics::Suppressed`.
//! - `MUST NOT` write or compact; the decision is pure after the read-only
//!   measurement.
//!
//! ## Limits
//!
//! - A redb no-progress result is remembered per path and measured usage; a
//!   changed file length, page size or allocated page count clears it.

/// Decide whether one database should compact under `Policy`.
pub fn Fn(
	Store:&Path,
	Policy:&Policy::Struct,
) -> Result<Decision::Struct, String> {
	if !Store.is_file() {
		return Ok(Decision::Struct {
			Compact:false,

			Reason:Reason::Absent,

			Usage:Usage::Struct::default(),
		});
	}

	let Usage = Measure::Fn(Store)?;

	let Suppressed = Metrics::Suppressed(Store, &Usage);

	Ok(Decision::Decide(&Usage, Policy, Suppressed))
}

use super::{Decision, Decision::Reason, Measure, Metrics, Policy, Usage};
