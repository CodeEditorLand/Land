//! # Hosted::TS::Block: renders a brace block with its statements indented
//!
//! ## Contract
//!
//! - `Fn(<Statements>) -> String`: renders a brace block with its statements
//!   indented.
//!
//! ## Limits
//!
//! - Pure string builder: no parsing or validation of the TypeScript it
//!   receives.

/// Renders a brace block with its statements indented.
pub fn Fn(Statements:&[String]) -> String {

	if Statements.is_empty() {
		return "{}".to_string();
	}

	format!("{{\n{}\n}}", super::Indent::Fn(&Statements.join("\n"), 1))
}
