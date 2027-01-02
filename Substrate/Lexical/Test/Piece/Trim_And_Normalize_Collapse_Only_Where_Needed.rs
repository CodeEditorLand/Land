//! # Lexical::Test::Piece::Trim_And_Normalize_Collapse_Only_Where_Needed: trim and normalize collapse only where needed

#[test]
fn Fn() {
	let Pieces = vec![Space(), Word("a"), Space(), Space(), Word("b"), Space()];

	assert_eq!(Trim(&Pieces).len(), 4);

	assert_eq!(Render::Text::Fn(&Normalize(&Pieces)), "a b");

	assert_eq!(
		Render::Text::Fn(&Normalize(&vec![
			Word("foo"),
			Space(),
			Punct("."),
			Space(),
			Word("bar")
		])),
		"foo.bar"
	);

	assert_eq!(
		Render::Text::Fn(&Normalize(&vec![
			Word("if"),
			Space(),
			Piece::Group(Group_Of(Delimiter::Parenthesis, vec![Word("x")])),
		])),
		"if (x)"
	);

	assert_eq!(
		Render::Text::Fn(&Normalize(&vec![
			Punct("!"),
			Space(),
			Piece::Group(Group_Of(Delimiter::Parenthesis, vec![Word("x")])),
		])),
		"!(x)"
	);

	assert_eq!(
		Render::Text::Fn(&Normalize(&vec![Piece::Group(Group_Of(
			Delimiter::Parenthesis,
			vec![Word("a"), Space(), Word("b")],
		))])),
		"(a b)"
	);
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
