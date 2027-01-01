//! # Lexical::Lexeme::Piece::Text::Normalize: Normalize

/// Normalise a piece slice, recursively normalising groups.
///
/// Source adapters that supply trivia use this to collapse whitespace runs;
/// the proc-macro token stream already has no trivia, so this is mostly a
/// recursive copy.
pub fn Fn(Pieces: &[Piece]) -> Vec<Piece> {
	let mut Output: Vec<Piece> = Vec::new();

	let mut Pending = false;

	for Each in Pieces {
		match Each {
			Piece::Leaf(Leaf) if Leaf.Trivia() => {
				Pending = true;
			},

			Piece::Leaf(Leaf) => {
				let Current = Piece::Leaf(Leaf.clone());

				if Pending {
					if let Some(Last) = Output.last() {
						if Needs_Space(Last, &Current) {
							Output.push(Piece::Leaf(Leaf {
								Joint: false,

								Kind: Kind::Trivia,

								Span: Span::call_site(),

								Text: String::from(" "),
							}));
						}
					}
				}

				Pending = false;

				Output.push(Current);
			},

			Piece::Group(Group) => {
				let Current = Piece::Group(Group {
					Delimiter: Group.Delimiter,

					Pieces: Fn(&Group.Pieces),
				});

				if Pending {
					if let Some(Last) = Output.last() {
						if Needs_Space(Last, &Current) {
							Output.push(Piece::Leaf(Leaf {
								Joint: false,

								Kind: Kind::Trivia,

								Span: Span::call_site(),

								Text: String::from(" "),
							}));
						}
					}
				}

				Pending = false;

				Output.push(Current);
			},
		}
	}

	Output
}

use proc_macro2::{
	Delimiter as Pm_Delimiter,
	Group as Pm_Group,
	Literal as Pm_Literal,
	Punct as Pm_Punct,
	Spacing as Pm_Spacing,
	Span,
	TokenStream as Stream,
	TokenTree as Pm_Tree,
};

use crate::Lexeme::Piece::{
	LexemePiece as Piece,
	Text::Needs_Space::Fn as Needs_Space,
	Token::{
		Delimiter::TokenDelimiter as Delimiter,
		Kind::TokenKindEnum as Kind,
		Leaf::TokenLeaf as Leaf,
	},
	Tree::Group::TreeGroup as Group,
};
