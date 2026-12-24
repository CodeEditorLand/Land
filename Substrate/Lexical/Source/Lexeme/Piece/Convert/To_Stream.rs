//! # Lexical::Lexeme::Piece::Convert::To_Stream: To_Stream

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
use crate::Lexeme::Piece::Text::Next_Is_Punct::Fn as Next_Is_Punct;

/// Convert Lexical pieces back into a proc-macro token stream.
pub fn Fn(Pieces:&[Piece]) -> Stream {
	let mut Output = Stream::new();

	for (Index, Each) in Pieces.iter().enumerate() {
		match Each {
			Piece::Group(Group) => {
				Output.extend(Some(Pm_Tree::Group(Pm_Group::new(
					match Group.Delimiter {
						Delimiter::Parenthesis => Pm_Delimiter::Parenthesis,

						Delimiter::Brace => Pm_Delimiter::Brace,

						Delimiter::Bracket => Pm_Delimiter::Bracket,
					},
					Fn(&Group.Pieces),
				))));
			},

			Piece::Leaf(Leaf) => {
				if Leaf.Trivia() {
					continue;
				}

				if Leaf.Is_Ident() {
					Output.extend(Some(Pm_Tree::Ident(
						proc_macro2::Ident::new(&Leaf.Text, Leaf.Span),
					)));

					continue;
				}

				if Leaf.Is_Literal() {
					match Leaf.Text.parse::<Pm_Literal>() {
						Ok(mut Literal) => {
							Literal.set_span(Leaf.Span);

							Output.extend(Some(Pm_Tree::Literal(Literal)));
						},

						Err(_) => {
							Output.extend(Some(Pm_Tree::Ident(
								proc_macro2::Ident::new(&Leaf.Text, Leaf.Span),
							)));
						},
					}

					continue;
				}

				let Chars:Vec<char> = Leaf.Text.chars().collect();

				for (At, Char) in Chars.iter().enumerate() {
					let mut Punct = Pm_Punct::new(
						*Char,
						match (match Chars.len() > 1 && At + 1 < Chars.len() {
							true => true,

							false => Next_Is_Punct(Pieces, Index + 1),
						}) || Leaf.Joint
						{
							true => Pm_Spacing::Joint,

							false => Pm_Spacing::Alone,
						},
					);

					Punct.set_span(Leaf.Span);

					Output.extend(Some(Pm_Tree::Punct(Punct)));
				}
			},
		}
	}

	Output
}
