//! # Lexicon::Render: pieces back to source text
//!
//! ## What this is
//!
//! Walks a piece tree and writes every leaf's text and every group's
//! delimiters. Because the tree keeps trivia, the rendered template is the
//! author's layout with holes filled in.
//!
//! ## Why it exists
//!
//! Expansion produces pieces, not strings; the generated `.rs` file needs the
//! ordinary Rust spelling of those pieces. One renderer is shared by the
//! expander, the reference table and the tests.
//!
//! ## What it refuses
//!
//! Nothing: rendering is total.

use crate::Piece::Piece;

/// Render a piece slice to text.
pub fn Text(Pieces:&[Piece]) -> String {

	let mut Output = String::new();

	for Each in Pieces {
		match Each {
			Piece::Leaf(Leaf) => Output.push_str(&Leaf.Text),

			Piece::Group(Group) => {
				Output.push_str(Group.Delimiter.Open());

				Output.push_str(&Text(&Group.Pieces));

				Output.push_str(Group.Delimiter.Close());
			},
		}
	}

	Output
}
