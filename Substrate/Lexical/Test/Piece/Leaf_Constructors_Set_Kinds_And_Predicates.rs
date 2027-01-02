//! # Lexical::Test::Piece::Leaf_Constructors_Set_Kinds_And_Predicates: leaf constructors set kinds and predicates

#[test]
fn Fn() {
	let Punct = Leaf::Punct("=>");

	assert_eq!(Punct.Kind, Kind::Punct);

	assert_eq!(Punct.Text, "=>");

	assert!(!Punct.Joint);

	assert!(!Punct.Trivia());

	assert!(!Punct.Is_Ident());

	assert!(!Punct.Is_Literal());

	let Ident = Leaf::Ident("name");

	assert_eq!(Ident.Kind, Kind::Ident);

	assert!(Ident.Is_Ident());

	assert!(!Ident.Is_Literal());

	assert!(
		Leaf {
			Joint: false,

			Kind: Kind::Punct,

			Span: Span::call_site(),

			Text: String::from("_"),
		}
		.Is_Ident()
	);

	assert!(
		Leaf {
			Joint: false,

			Kind: Kind::Literal,

			Span: Span::call_site(),

			Text: String::from("1u8"),
		}
		.Is_Literal()
	);

	assert!(Trivia_Leaf_Is_Trivia(&Space()));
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
