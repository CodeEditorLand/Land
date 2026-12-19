//! # Hosted::Markdown: markdown document composition
//!
//! ## Contract
//!
//! - `Heading(<Level>, <Text>) -> String`: renders `#`-prefixed, clamping
//!   `<Level>` to `1..=6` and trimming `<Text>`.
//! - `Paragraph(<Text>) -> String`: returns `<Text>` with surrounding
//!   whitespace trimmed.
//! - `Bullet(<Items>) -> String`: one `- ` item per entry, trimmed, joined by
//!   newlines.
//! - `CodeBlock(<Language>, <Code>) -> String`: a fenced block with trailing
//!   newlines in `<Code>` trimmed.
//! - `Document(<Blocks>) -> String`: trims blocks, drops empty ones, joins with
//!   blank lines and ends with one newline; empty input yields `""`.
//!
//! ## Limits
//!
//! - Pure string builders: no Markdown parsing, escaping, or validation of
//!   inline syntax.

/// Renders a `#`-prefixed heading, clamping the level to 1..=6.
pub fn Heading(Level:usize, Text:&str) -> String {
	let Level = Level.clamp(1, 6);

	format!("{} {}", "#".repeat(Level), Text.trim())
}

/// Renders a paragraph with surrounding whitespace trimmed.
pub fn Paragraph(Text:&str) -> String { Text.trim().to_string() }

/// Renders a bullet list with one `- ` item per entry.
pub fn Bullet(Items:&[&str]) -> String {
	Items
		.iter()
		.map(|Item| format!("- {}", Item.trim()))
		.collect::<Vec<_>>()
		.join("\n")
}

/// Renders a fenced code block; trailing newlines in `Code` are trimmed.
pub fn CodeBlock(Language:&str, Code:&str) -> String {
	let Body = Code.trim_end_matches('\n');

	format!("```{Language}\n{Body}\n```")
}

/// Joins blocks with blank lines and ends the document with one newline.
pub fn Document(Blocks:&[String]) -> String {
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
