//! # Hosted::Test::Markdown::Block::Composes_Blocks_Into_A_Document: block composition
//!
//! ## Contract
//!
//! - `Markdown::Block::Heading::Fn(<Level>, <Text>)` MUST clamp the level to at
//!   most 6 `#` characters and render `#`-prefixed text.
//! - `Markdown::Block::Paragraph::Fn(<Text>)` MUST trim surrounding whitespace
//!   and keep interior newlines.
//! - `Markdown::Block::Bullet::Fn(<Items>)` MUST render one `- <Item>` line per
//!   item.
//! - `Markdown::Block::CodeBlock::Fn(<Language>, <Code>)` MUST fence the code
//!   with triple backticks, trim trailing blank lines and label the fence with
//!   `<Language>`.
//! - `Markdown::Block::Document::Fn(<Blocks>)` MUST join non-empty blocks with
//!   a blank line and end with a newline.

/// Heading, paragraph, bullet, code block and document composition render the
/// expected text.
#[test]
fn Fn() {

	assert_eq!(
		Markdown::Block::Heading::Fn(1, "Water overrides"),

		"# Water overrides"
	);

	assert_eq!(Markdown::Block::Heading::Fn(9, "Deep"), "###### Deep");

	assert_eq!(
		Markdown::Block::Paragraph::Fn("  First line\nsecond line  "),

		"First line\nsecond line"
	);

	assert_eq!(
		Markdown::Block::Bullet::Fn(&["alpha", "beta"]),

		concat!("- alpha\n", "- beta")
	);

	assert_eq!(
		Markdown::Block::CodeBlock::Fn("rust", "fn main() {}\n\n"),

		concat!("```rust\n", "fn main() {}\n", "```")
	);

	assert_eq!(
		Markdown::Block::Document::Fn(&[
			Markdown::Block::Heading::Fn(1, "Title"),

			Markdown::Block::Paragraph::Fn("Body"),

			Markdown::Block::Bullet::Fn(&["one", "two"]),

			Markdown::Block::CodeBlock::Fn("rust", "let x = 1;\n"),
		]),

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

use Hosted::Markdown;
