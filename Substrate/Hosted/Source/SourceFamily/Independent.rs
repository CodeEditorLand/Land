//! # Hosted::SourceFamily::Independent: whether sources span two lineages
//!
//! ## Contract
//!
//! - `Fn(<Sources>) -> bool`: true only when at least two distinct known
//!   lineages are present; same-family sources (for example `Policy.json` and
//!   `Unobservable.json`, or `Harness/Events.json` and `Replay.json`) never
//!   satisfy independence.
//! - `MUST` require at least two distinct lineages (mechanism: `len() >= 2`
//!   over `IndependentFamilies::Fn`).
//!
//! ## Limits
//!
//! - Unknown labels never contribute to independence.
//! - Counts lineages, not sources: two sources of different labels in one
//!   lineage are not independent.

/// Whether the sources span at least two distinct known lineages.
pub fn Fn(Sources:&[String]) -> bool {

	super::IndependentFamilies::Fn(Sources).len() >= 2
}
