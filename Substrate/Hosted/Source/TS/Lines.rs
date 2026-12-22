//! # Hosted::TS::Lines: joins non-empty lines with one newline and ends with one newline
//!
//! ## Contract
//!
//! - `Fn(<Items>) -> String`: joins non-empty lines with one newline and ends
//!   with one newline.
//!
//! ## Limits
//!
//! - Pure string builder: no parsing or validation of the TypeScript it
//!   receives.

/// Joins non-empty lines with one newline and ends with one newline.
pub fn Fn(Items:&[String]) -> String {

	let Items:Vec<&str> = Items
		.iter()
		.map(String::as_str)
		.filter(|Item| !Item.trim().is_empty())
		.collect();

	if Items.is_empty() {
		return String::new();
	}

	format!("{}\n", Items.join("\n"))
}
