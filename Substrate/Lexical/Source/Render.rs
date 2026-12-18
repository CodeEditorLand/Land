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
