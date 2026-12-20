//! # Lexical::Render: pieces back to source text
//!
//! ## Contract
//!
//! - Rendering MUST walk a piece tree and write every leaf's text and group
//!   delimiters; the result MUST keep the author's layout with holes filled.
//! - Rendering MUST be total.
//!
//! ## Limits
//!
//! - One renderer shared by expander, reference table and tests.
//! - Expansion produces pieces, not strings.

use crate::Piece::Piece;

/// Render a piece slice to text.
pub fn Text(Pieces:&[Piece]) -> String {

	let mut Output = Hosted::Text::Builder::New();

	for Each in Pieces {
		match Each {
			Piece::Leaf(Leaf) => {
				Output.Text(&Leaf.Text);
			},

			Piece::Group(Group) => {
				Output.Text(Group.Delimiter.Open());

				Output.Text(&Text(&Group.Pieces));

				Output.Text(Group.Delimiter.Close());
			},
		}
	}

	Output.Finish()
}
