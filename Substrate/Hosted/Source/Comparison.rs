//! # Hosted::Comparison: comparison-pair receipt metadata
//!
//! ## Contract
//!
//! - `Pair(Reference, Candidate, Independent, Feasible) -> Value`: returns
//!   `{candidate, feasible, independent, proven, reference, status}` where
//!   `proven` is `independent && feasible` and `status` is `Proven` when
//!   proven, else `Not_Proven`.
//! - `MUST` keep the six field names fixed so every receipt names its
//!   reference, candidate, independence and feasibility with one spelling
//!   (mechanism: callers merge this value verbatim).
//!
//! ## Limits
//!
//! - Produces metadata only; the caller decides which comparison, if any, was
//!   performed and validates the reference and candidate strings.

/// Builds the comparison-pair metadata for a receipt.
pub fn Pair(
	Reference: &str,

	Candidate: &str,

	Independent: bool,

	Feasible: bool,
) -> Value {

	let Proven = Independent && Feasible;

	json!({
		"candidate": Candidate,
		"feasible": Feasible,
		"independent": Independent,
		"proven": Proven,
		"reference": Reference,
		"status": if Proven { "Proven" } else { "Not_Proven" },
	})
}

use serde_json::{Value, json};
