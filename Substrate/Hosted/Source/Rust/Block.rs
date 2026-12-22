//! # Hosted::Rust::Block: a brace block with indented statements
//!
//! ## Contract
//!
//! - `Fn(<Statements>) -> String`: a brace block with the statements indented
//!   one tab; `{}` when empty.
//! - `MUST` return `{}` for an empty statement list (mechanism: the `match`
//!   arm).
//!
//! ## Limits
//!
//! - Does not validate the statements; no escaping.

/// Renders a brace block with its statements indented one tab.
pub fn Fn(Statements:&[String]) -> String {

	match Statements.is_empty() {
		true => String::from("{}"),

		false => {
			format!("{{\n{}\n}}", super::Indent::Fn(&Statements.join("\n"), 1))
		},
	}
}
