//! # Eliminate::Transform::Analyze::Live::Captures: whether a literal token carries a `{Target}` capture

/// Whether a literal token's text carries a `{Name}` capture of `Target`.
pub fn Fn(Literal: &str, Target: &str) -> bool {
	let mut Names = Vec::new();

	CollectFormatNames::Fn(Literal, &mut Names);

	Names.iter().any(|Each| Each == Target)
}

use super::Collect::CollectFormatNames;
