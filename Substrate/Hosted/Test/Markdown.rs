//! # Hosted::Test::Markdown: markdown block and document composition

#![allow(non_snake_case, non_camel_case_types, non_upper_case_globals)]

use Hosted::Markdown;

#[test]
fn Markdown_Composes_Blocks_Into_A_Document() {
	assert_eq!(Markdown::Heading(1, "Water overrides"), "# Water overrides");

	assert_eq!(Markdown::Heading(9, "Deep"), "###### Deep");

	assert_eq!(
		Markdown::Paragraph("  First line\nsecond line  "),
		"First line\nsecond line"
	);

	assert_eq!(
		Markdown::Bullet(&["alpha", "beta"]),
		concat!("- alpha\n", "- beta")
	);

	assert_eq!(
		Markdown::CodeBlock("rust", "fn main() {}\n\n"),
		concat!("```rust\n", "fn main() {}\n", "```")
	);

	let Document = Markdown::Document(&[
		Markdown::Heading(1, "Title"),
		Markdown::Paragraph("Body"),
		Markdown::Bullet(&["one", "two"]),
		Markdown::CodeBlock("rust", "let x = 1;\n"),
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
fn Markdown_Document_Empty_Returns_Empty() {
	assert_eq!(Markdown::Document(&[]), "");

	assert_eq!(Markdown::Document(&[Markdown::Paragraph("   ")]), "");
}
