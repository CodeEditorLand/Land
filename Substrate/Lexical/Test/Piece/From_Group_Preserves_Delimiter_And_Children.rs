//! # Lexical::Test::Piece::From_Group_Preserves_Delimiter_And_Children: from group preserves delimiter and children

#[test]
fn Fn() {
	let Stream: TokenStream = "(x)".parse().expect("lexes");

	let Some(TokenTree::Group(Group)) = Stream.into_iter().next() else {
		panic!("expected one group");
	};

	let Converted = From_Group(&Group);

	assert_eq!(Converted.Delimiter, Delimiter::Parenthesis);

	assert_eq!(Render::Text::Fn(&Converted.Pieces), "x");

	let Built = Group_Of(Delimiter::Bracket, vec![Word("y")]);

	assert_eq!(Built.Delimiter, Delimiter::Bracket);

	assert_eq!(Render::Text::Fn(&Built.Pieces), "y");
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
