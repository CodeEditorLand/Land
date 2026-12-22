//! # Hosted::TS::Union_Lines: renders a multi-line union expression with one | <Value> line per member
//!
//! ## Contract
//!
//! - `Fn(<Values>) -> String`: renders a multi-line union expression with one
//!   `| <Value>` line per member.
//!
//! ## Limits
//!
//! - Pure string builder: no parsing or validation of the TypeScript it
//!   receives.

/// Renders a multi-line union expression with one `| <Value>` line per member.
pub fn Fn(Values:&[String]) -> String {

	if Values.is_empty() {
		return "never".to_string();
	}

	let Body:Vec<String> =
		Values.iter().map(|Value| format!("	| {Value}")).collect();

	format!("\n{}", Body.join("\n"))
}
