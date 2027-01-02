//! # Lexical::Test::Block::Support::GroupPieces: the pieces inside the first group of a parsed source

pub fn Fn(Source: &str) -> Vec<Piece> {
	let Pieces = Pieces(Source);

	let Some(Piece::Group(Group)) = Pieces.get(1) else {
		panic!("expected a group after the call name");
	};

	Group.Pieces.clone()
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

use crate::Support::Pieces::Fn as Pieces;
