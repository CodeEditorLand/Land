//! # Hosted::Test::Markdown::Block::Fence_Body_Strips_Opening_Line_And_Closing_Fence: fence body stripping
//!
//! ## Contract
//!
//! - `Markdown::Block::FenceBody::Fn(<Text>)` MUST strip a leading fenced
//!   opening line and its closing fence line, preserving one trailing newline,
//!   and MUST ignore content after the closing fence.
//! - Unfenced text MUST keep literal trailing backticks.

/// `Markdown::Block::FenceBody::Fn` strips a leading fenced opening line and
/// trailing closing fence.
#[test]
fn Fn() {

	assert_eq!(
		Markdown::Block::FenceBody::Fn("```rust\n//! # Title\n//! Body\n```\n"),

		"//! # Title\n//! Body\n"
	);

	assert_eq!(
		Markdown::Block::FenceBody::Fn("```text\nGenerated note.\n```\n"),

		"Generated note.\n"
	);

	assert_eq!(
		Markdown::Block::FenceBody::Fn(
			"```rust\n//! # Title\n//! Body\n```\n\n---\n\n## Reference Links\n\n[Land]: https://example.test\n"
		),

		"//! # Title\n//! Body\n"
	);

	assert_eq!(
		Markdown::Block::FenceBody::Fn("Unfenced text.\n\n"),

		"Unfenced text.\n"
	);

	assert_eq!(
		Markdown::Block::FenceBody::Fn("Unfenced text ending in ```\n"),

		"Unfenced text ending in ```\n",

		"unfenced text keeps its literal trailing backticks"
	);
}

use Hosted::Markdown;
