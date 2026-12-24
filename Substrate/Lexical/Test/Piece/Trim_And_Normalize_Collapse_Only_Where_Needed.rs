//! # Lexical::Test::Piece::Trim_And_Normalize_Collapse_Only_Where_Needed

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
