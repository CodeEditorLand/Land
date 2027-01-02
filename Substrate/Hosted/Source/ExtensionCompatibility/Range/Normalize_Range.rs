//! # Hosted::ExtensionCompatibility::Range::Normalize_Range: a trimmed range; an empty range is unconstrained

/// A trimmed range; an empty range is unconstrained.
pub fn Fn(Range: &str) -> String {
	let Trimmed = Range.trim();

	match Trimmed.is_empty() {
		true => String::from("*"),

		false => Trimmed.to_string(),
	}
}
