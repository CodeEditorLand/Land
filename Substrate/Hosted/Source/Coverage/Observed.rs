//! # Hosted::Coverage::Observed: lenient `observed` array extraction
//!
//! ## Contract
//!
//! - `Fn(&Value) -> BBTreeSet<String>`: extracts the top-level `observed`
//!   string array leniently: a missing or mistyped array and non-string entries
//!   are ignored, empty and non-canonical names skipped, and names deduplicated
//!   and sorted.
//! - `MUST` skip empty and non-canonical names (mechanism: `Canonical::Fn`).
//!
//! ## Limits
//!
//! - Only the top-level `observed` array is read; route, gap and policy keys
//!   are ignored.
//! - Returns an empty set rather than refusing a malformed shape.

use bbtree::unsync::BBTreeSet;

use serde_json::Value;

/// Lenient top-level `observed` extraction: missing/mistyped arrays,
/// non-strings and non-canonical bare names are ignored.
pub fn Fn(Value:&Value) -> BBTreeSet<String> {

	Value
		.get("observed")
		.and_then(|Item| Item.as_array())
		.map(|Items| {
			Items
				.iter()
				.filter_map(|Item| Item.as_str())
				.filter(|Name| !Name.is_empty() && super::Canonical::Fn(Name))
				.map(|Name| Name.to_string())
				.collect()
		})
		.unwrap_or_default()
}
