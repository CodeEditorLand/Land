//! # Hosted::Markdown: markdown document composition
//!
//! ## What this is
//!
//! One owner for markdown text construction: `Heading`, `Paragraph`, `Bullet`
//! and `CodeBlock` render one block each, and `Document` joins blocks with
//! blank lines and a final newline. Callers compose blocks from structured
//! data and prose fragments instead of substituting into a whole template.
//!
//! ## What it refuses
//!
//! - Nothing: pure string builders.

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
