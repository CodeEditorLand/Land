//! # Hosted::Template::Lines: items one per line, no trailing newline
//!
//! ## Contract
//!
//! - `Fn(<Items>, <Indent>) -> String`: renders items one per line, each
//!   prefixed with `<Indent>`, without a trailing newline; empty input yields
//!   `""`.
//! - `MUST` join items with a single newline and no trailing newline
//!   (mechanism: `join`).
//!
//! ## Limits
//!
//! - Does not add commas or a leading newline.
//! - Does not escape the item text.

/// Renders items one per line without a trailing newline.
pub fn Fn(Items:&[String], Indent:&str) -> String {

	Items
		.iter()
		.map(|Item| format!("{Indent}{Item}"))
		.collect::<Vec<_>>()
		.join("\n")
}
