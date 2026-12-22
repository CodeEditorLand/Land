//! # Hosted::TS::TypeLiteral: renders a multi-line object type literal
//!
//! ## Contract
//!
//! - `Fn(<Members>) -> String`: renders a multi-line object type literal.
//!
//! ## Limits
//!
//! - Pure string builder: no parsing or validation of the TypeScript it
//!   receives.

/// Renders a multi-line object type literal.
pub fn Fn(Members:&[String]) -> String {

	if Members.is_empty() {
		return "{}".to_string();
	}

	format!("{{\n{}\n}}", super::Indent::Fn(&Members.join("\n"), 1))
}
