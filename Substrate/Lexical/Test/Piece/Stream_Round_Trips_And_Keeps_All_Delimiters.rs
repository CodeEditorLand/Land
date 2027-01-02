//! # Lexical::Test::Piece::Stream_Round_Trips_And_Keeps_All_Delimiters: stream round trips and keeps all delimiters

#[test]
fn Fn() {
	let Stream: TokenStream =
		"foo(bar, 1) + [x] { y }".parse().expect("source lexes");

	let Pieces = From_Stream(Stream.clone());

	assert_eq!(Pieces.len(), 5);

	assert_eq!(To_Stream(&Pieces).to_string(), Stream.to_string());

	let Delimiters: Vec<Delimiter> = Pieces
		.iter()
		.filter_map(|Each| {
			match Each {
				Piece::Group(Group) => Some(Group.Delimiter),

				_ => None,
			}
		})
		.collect();

	assert_eq!(
		Delimiters,
		vec![Delimiter::Parenthesis, Delimiter::Bracket, Delimiter::Brace]
	);

	assert_eq!(Delimiter::Parenthesis.Open(), "(");

	assert_eq!(Delimiter::Parenthesis.Close(), ")");

	assert_eq!(Delimiter::Brace.Open(), "{");

	assert_eq!(Delimiter::Brace.Close(), "}");

	assert_eq!(Delimiter::Bracket.Open(), "[");

	assert_eq!(Delimiter::Bracket.Close(), "]");
}

use proc_macro2::{Span, TokenStream, TokenTree};
use Lexical::Lexeme::{
	Piece::{
		Convert::{
			From_Group::Fn as From_Group,
			From_Stream::Fn as From_Stream,
			Group_Of::Fn as Group_Of,
			To_Stream::Fn as To_Stream,
		},
		LexemePiece as Piece,
		Text::{
			Is_Punct::Fn as Is_Punct,
			Neutralize::Fn as Neutralize,
			Normalize::Fn as Normalize,
			Trim::Fn as Trim,
		},
		Token::{
			Delimiter::TokenDelimiter as Delimiter,
			Kind::TokenKindEnum as Kind,
			Leaf::TokenLeaf as Leaf,
		},
	},
	Render,
};

use crate::Support::{
	Punct::Fn as Punct,
	Space::Fn as Space,
	TriviaLeafIsTrivia::Fn as Trivia_Leaf_Is_Trivia,
	Word::Fn as Word,
};
