//! # Lexical::Test::Piece::Is_Punct_Requires_A_Non_Ident_Leaf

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
	assert!(Is_Punct(&Punct("="), "="));

	assert!(!Is_Punct(&Word("="), "="));

	assert!(!Is_Punct(
		&Piece::Group(Group_Of(Delimiter::Parenthesis, Vec::new())),
		"="
	));
}
