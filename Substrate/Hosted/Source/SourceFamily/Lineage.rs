//! # Hosted::SourceFamily::Lineage: the independence lineage of a source
//!
//! ## Contract
//!
//! - `Fn(<Source>) -> &'static str`: the independence lineage of a source;
//!   `Replay` collapses into `Probe` because `Replay.json` is derived from the
//!   runtime probe ledger, and every other family is its own lineage.
//! - `MUST` collapse only `Replay` into `Probe` (mechanism: the single `match`
//!   arm).
//!
//! ## Limits
//!
//! - Inherits `Family::Fn`'s classification; an unknown source is `Unknown`.

/// Returns the independence lineage of a source: `Replay` collapses into
/// `Probe` because the replay ledger is derived from the probe ledger.
pub fn Fn(Source:&str) -> &'static str {

	match super::Family::Classify::Fn(Source) {
		super::Family::Replay::Const => super::Family::Probe::Const,

		Other => Other,
	}
}
