//! # Hosted::TS::Document: joins top-level blocks with blank lines and ends the document with one newline
//!
//! ## Contract
//!
//! - `Fn(<Blocks>) -> String`: joins top-level blocks with blank lines and ends
//!   the document with one newline.
//!
//! ## Limits
//!
//! - Pure string builder: no parsing or validation of the TypeScript it
//!   receives.

/// Joins top-level blocks with blank lines and ends the document with one
/// newline.
pub fn Fn(Blocks:&[String]) -> String {

	let Blocks:Vec<&str> = Blocks
		.iter()
		.map(|Block| Block.trim())
		.filter(|Block| !Block.is_empty())
		.collect();

	if Blocks.is_empty() {
		return String::new();
	}

	format!("{}\n", Blocks.join("\n\n"))
}
