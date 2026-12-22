//! # Hosted::TS::InlineTypeLiteral: renders an inline object type literal
//!
//! ## Contract
//!
//! - `Fn(<Members>) -> String`: renders an inline object type literal.
//!
//! ## Limits
//!
//! - Pure string builder: no parsing or validation of the TypeScript it
//!   receives.

/// Renders an inline object type literal.
pub fn Fn(Members:&[String]) -> String {

	if Members.is_empty() {
		"{}".to_string()
	} else {
		format!("{{ {} }}", Members.join(" "))
	}
}
