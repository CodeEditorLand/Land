//! # Hosted::Template::Items: comma-terminated items one per line
//!
//! ## Contract
//!
//! - `Fn(<Items>, <Indent>) -> String`: renders comma-terminated items one per
//!   line with a leading newline and trailing newline, each prefixed with
//!   `<Indent>`; empty input yields `""`.
//! - `MUST` return an empty string for an empty list (mechanism: early
//!   return).
//!
//! ## Limits
//!
//! - Adds the comma itself; the item text is not inspected.
//! - Does not escape the item text.

/// Renders comma-terminated items one per line with a leading and trailing
/// newline.
pub fn Fn(Items:&[String], Indent:&str) -> String {
	if Items.is_empty() {
		return String::new();
	}

	let Body:Vec<String> =
		Items.iter().map(|Item| format!("{Indent}{Item},\n")).collect();

	format!("\n{}", Body.concat())
}
