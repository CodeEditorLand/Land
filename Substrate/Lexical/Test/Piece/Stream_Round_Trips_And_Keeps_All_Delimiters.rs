//! # Lexical::Test::Piece::Stream_Round_Trips_And_Keeps_All_Delimiters

use proc_macro2::{Span, TokenStream, TokenTree};
use Lexical::{
	Lexeme::{
		Piece::{
			Convert::{
				From_Group::Fn as From_Group,
				From_Stream::Fn as From_Stream,
				Group_Of::Fn as Group_Of,
				To_Stream::Fn as To_Stream,
			},
			Enum as Piece,
			Text::{
				Is_Punct::Fn as Is_Punct,
				Neutralize::Fn as Neutralize,
				Normalize::Fn as Normalize,
				Trim::Fn as Trim,
			},
			Token::{
				Delimiter::Enum as Delimiter,
				Kind::Enum as Kind,
				Leaf::Struct as Leaf,
			},
		},
		Render,
	},
};

use crate::Support::Word::Fn as Word;
use crate::Support::Punct::Fn as Punct;
use crate::Support::Space::Fn as Space;
use crate::Support::TriviaLeafIsTrivia::Fn as Trivia_Leaf_Is_Trivia;

#[test]
fn Fn() {
	let Stream:TokenStream =
		"foo(bar, 1) + [x] { y }".parse().expect("source lexes");

	let Pieces = From_Stream(Stream.clone());

	assert_eq!(Pieces.len(), 5);

	assert_eq!(To_Stream(&Pieces).to_string(), Stream.to_string());

	let Delimiters:Vec<Delimiter> = Pieces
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
