//! # Hosted::Test::Markdown: markdown block and document composition
//!
//! ## Contract
//!
//! - `Markdown::Heading::Fn(<Level>, <Text>)` MUST clamp the level to at most 6
//!   `#` characters and render `#`-prefixed text.
//! - `Markdown::Paragraph::Fn(<Text>)` MUST trim surrounding whitespace and
//!   keep interior newlines.
//! - `Markdown::Bullet::Fn(<Items>)` MUST render one `- <Item>` line per item.
//! - `Markdown::CodeBlock::Fn(<Language>, <Code>)` MUST fence the code with
//!   triple backticks, trim trailing blank lines and label the fence with
//!   `<Language>`.
//! - `Markdown::FenceBody::Fn(<Text>)` MUST strip a leading fenced opening line
//!   and trailing closing fence, preserving one trailing newline.
//! - `Markdown::Document::Fn(<Blocks>)` MUST join non-empty blocks with a blank
//!   line and end with a newline; an empty block list or a whitespace-only
//!   paragraph MUST produce the empty string.
//!
//! ## Limits
//!
//! - Only the listed block kinds and sample texts are asserted; inline markup
//!   and escaping are not covered.
//! - No file or terminal output is tested.
//!
//! Because: generated documentation pages depend on these exact line breaks.

#![allow(non_snake_case, non_camel_case_types, non_upper_case_globals)]

use Hosted::Markdown;

#[test]
fn Markdown_Composes_Blocks_Into_A_Document() {
	assert_eq!(
		Markdown::Heading::Fn(1, "Water overrides"),
		"# Water overrides"
	);

	assert_eq!(Markdown::Heading::Fn(9, "Deep"), "###### Deep");

	assert_eq!(
		Markdown::Paragraph::Fn("  First line\nsecond line  "),
		"First line\nsecond line"
	);

	assert_eq!(
		Markdown::Bullet::Fn(&["alpha", "beta"]),
		concat!("- alpha\n", "- beta")
	);

	assert_eq!(
		Markdown::CodeBlock::Fn("rust", "fn main() {}\n\n"),
		concat!("```rust\n", "fn main() {}\n", "```")
	);

	let Document = Markdown::Document::Fn(&[
		Markdown::Heading::Fn(1, "Title"),
		Markdown::Paragraph::Fn("Body"),
		Markdown::Bullet::Fn(&["one", "two"]),
		Markdown::CodeBlock::Fn("rust", "let x = 1;\n"),
	]);

	assert_eq!(
		Document,
		concat!(
			"# Title\n",
			"\n",
			"Body\n",
			"\n",
			"- one\n",
			"- two\n",
			"\n",
			"```rust\n",
			"let x = 1;\n",
			"```\n"
		)
	);
}

#[test]
fn Markdown_Fence_Body_Strips_Opening_Line_And_Closing_Fence() {
	assert_eq!(
		Markdown::FenceBody::Fn("```rust\n//! # Title\n//! Body\n```\n"),
		"//! # Title\n//! Body\n"
	);

	assert_eq!(
		Markdown::FenceBody::Fn("```text\nGenerated note.\n```\n"),
		"Generated note.\n"
	);

	assert_eq!(
		Markdown::FenceBody::Fn("Unfenced text.\n\n"),
		"Unfenced text.\n"
	);
}

#[test]
fn Markdown_Document_Empty_Returns_Empty() {
	assert_eq!(Markdown::Document::Fn(&[]), "");

	assert_eq!(Markdown::Document::Fn(&[Markdown::Paragraph::Fn("   ")]), "");
}

#[test]
fn Markdown_Format_Pads_Pipe_Tables() {
	let Input = "| Id | Name |\n|---|---|\n| `a` | long value |\n";

	assert_eq!(
		Markdown::Format::Fn(Input),
		"| Id  | Name       |\n| --- | ---------- |\n| `a` | long value |\n"
	);
}

#[test]
fn Markdown_Format_Keeps_Code_Span_Pipe_In_Cell() {
	let Input = "| A | B |\n|---|---|\n| `x|y` | z |\n";

	let Out = Markdown::Format::Fn(Input);

	assert!(Out.contains("`x|y`"), "got: {Out}");

	assert_eq!(Out.lines().count(), 3);
}

#[test]
fn Markdown_Format_Leaves_Ragged_Row_As_Authored() {
	let Input = "| A | B |\n|---|---|\n| 1 | 2 | 3 |\n";

	assert_eq!(
		Markdown::Format::Fn(Input),
		"| A   | B   |\n| --- | --- |\n| 1 | 2 | 3 |\n"
	);
}
