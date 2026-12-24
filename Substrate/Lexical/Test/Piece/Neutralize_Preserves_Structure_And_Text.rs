//! # Lexical::Test::Piece::Neutralize_Preserves_Structure_And_Text

#[test]
fn Fn() {
	let Stream:TokenStream = "foo(bar, [baz])".parse().expect("lexes");

	let Pieces = From_Stream(Stream.clone());

	let Neutral = Neutralize(&Pieces);

	assert_eq!(To_Stream(&Neutral).to_string(), Stream.to_string());

	assert_eq!(Render::Text::Fn(&Neutral), Render::Text::Fn(&Pieces));
}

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
