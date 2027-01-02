//! # Lexical::Test::Piece::Support::Punct: a punct leaf piece for the given text

pub fn Fn(Text: &str) -> Piece { Piece::Leaf(Leaf::Punct(Text)) }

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
	Space::Fn as Space,
	TriviaLeafIsTrivia::Fn as Trivia_Leaf_Is_Trivia,
	Word::Fn as Word,
};
