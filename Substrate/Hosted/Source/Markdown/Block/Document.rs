//! # Hosted::Markdown::Block::Document: blocks joined into a document
//!
//! ## Contract
//!
//! - `Fn(<Blocks>) -> String`: trims blocks, drops empty ones, joins with blank
//!   lines and ends with one newline; empty input yields `""`.
//! - `MUST` drop empty blocks after trimming (mechanism: `filter`).
//!
//! ## Limits
//!
//! - Does not escape or reflow block content.
//! - The document always ends with exactly one newline when non-empty.

/// Joins blocks with blank lines and ends the document with one newline.
pub fn Fn(Blocks: &[String]) -> String {
	let Blocks: Vec<&str> = Blocks
		.iter()
		.map(|Block| Block.trim())
		.filter(|Block| !Block.is_empty())
		.collect();

	if Blocks.is_empty() {
		return String::new();
	}

	format!("{}\n", Blocks.join("\n\n"))
}
