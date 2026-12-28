//! # Lexical::Test::Block::Support::Pieces

pub fn Fn(Source:&str) -> Vec<Piece> {

	From_Stream(Source.parse::<TokenStream>().expect("source lexes"))
}

use proc_macro2::{Span, TokenStream};

use Lexical::{
	Declare::{
		Block as Block_Module,
		Block::{Argument, Body::Enum as Body},
		Cursor,
	},
	Lexeme::{
		Piece::{
			Convert::{
				From_Stream::Fn as From_Stream,
				Group_Of::Fn as Group_Of,
			},
			Enum as Piece,
			Token::{
				Delimiter::Enum as Delimiter,
				Kind::Enum as Kind,
				Leaf::Struct as Leaf,
			},
		},
		Render,
	},
};

use crate::Support::GroupPieces::Fn as Group_Pieces;
