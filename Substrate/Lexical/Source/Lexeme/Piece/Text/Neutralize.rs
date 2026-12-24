//! # Lexical::Lexeme::Piece::Text::Neutralize: Neutralize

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

use crate::Lexeme::Piece::Token::Delimiter::Enum as Delimiter;
use crate::Lexeme::Piece::Token::Leaf::Struct as Leaf;
use crate::Lexeme::Piece::Tree::Group::Struct as Group;
use crate::Lexeme::Piece::Enum as Piece;

/// Return a copy of the pieces with every leaf span replaced by the call
/// site. A table cached across proc-macro invocations must not hold spans
/// from an earlier invocation; call-site spans are valid everywhere.
pub fn Fn(Pieces:&[Piece]) -> Vec<Piece> {
	Pieces
		.iter()
		.map(|Each| {
			match Each {
				Piece::Leaf(Leaf) => {
					Piece::Leaf(Leaf { Span:Span::call_site(), ..Leaf.clone() })
				},

				Piece::Group(Group) => {
					Piece::Group(Group {
						Delimiter:Group.Delimiter,
						Pieces:Fn(&Group.Pieces),
					})
				},
			}
		})
		.collect()
}
