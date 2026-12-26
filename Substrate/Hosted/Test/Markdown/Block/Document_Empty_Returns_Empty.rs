//! # Hosted::Test::Markdown::Block::Document_Empty_Returns_Empty: empty document
//!
//! ## Contract
//!
//! - `Markdown::Block::Document::Fn(<Blocks>)` MUST produce the empty string
//!   for an empty block list or a whitespace-only paragraph.

/// An empty block list and a whitespace-only paragraph produce the empty
/// string.
#[test]
fn Fn() {

	assert_eq!(Markdown::Block::Document::Fn(&[]), "");

	assert_eq!(
		Markdown::Block::Document::Fn(&[Markdown::Block::Paragraph::Fn("   ")]),

		""
	);
}

use Hosted::Markdown;
