//! # Hosted::Text::Truthy: permissive environment/config truthiness
//!
//! ## Contract
//!
//! - `Fn(<Text>) -> bool`: trims surrounding whitespace and folds ASCII case;
//!   `1`, `true`, `yes`, `on` and `enabled` are true, everything else false.
//!
//! ## Limits
//!
//! - Every unrecognised token is false; callers that must reject a typo use
//!   `Flag::Parse` instead.

/// Whether a switch token names an enabled state.
pub fn Fn(Value:&str) -> bool {

	matches!(
		Value.trim().to_ascii_lowercase().as_str(),

		"1" | "true" | "yes" | "on" | "enabled"
	)
}
