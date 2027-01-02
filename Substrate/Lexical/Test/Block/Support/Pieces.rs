//! # Lexical::Test::Block::Support::Pieces: parse source text into lexeme pieces

pub fn Fn(Source: &str) -> Vec<Piece> {
	From_Stream(Source.parse::<TokenStream>().expect("source lexes"))
}

use proc_macro2::{Span, TokenStream};
use Lexical::{
	Declare::{
		Block as Block_Module,
		Block::{Argument, Body::BlockBodyEnumType as Body},
		Cursor,
	},
	Lexeme::{
		Piece::{
			Convert::{
				From_Stream::Fn as From_Stream,
				Group_Of::Fn as Group_Of,
			},
			LexemePiece as Piece,
			Token::{
				Delimiter::TokenDelimiter as Delimiter,
				Kind::TokenKindEnum as Kind,
				Leaf::TokenLeaf as Leaf,
			},
		},
		Render,
	},
};

use crate::Support::GroupPieces::Fn as Group_Pieces;
