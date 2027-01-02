//! # Lexical::Test::Folder::Hole_Builds_The_Hash_Identifier_Pair: hole builds the hash identifier pair

#[test]
fn Fn() {
	let Pieces = Hole::Fn("Input");

	assert_eq!(Pieces.len(), 2);

	match &Pieces[0] {
		Piece::Leaf(Leaf) => {
			assert_eq!(Leaf.Kind, Kind::Punct);

			assert_eq!(Leaf.Text, "#");
		},

		_ => panic!("hole must start with punctuation"),
	}

	match &Pieces[1] {
		Piece::Leaf(Leaf) => {
			assert_eq!(Leaf.Kind, Kind::Ident);

			assert_eq!(Leaf.Text, "Input");
		},

		_ => panic!("hole must end with an identifier"),
	}

	assert_eq!(Render::Text::Fn(&Pieces), "#Input");
}

use proc_macro2::{Span, TokenStream};
use Lexical::{
	Declare::{
		Block as Block_Module,
		Block::{
			Body::BlockBodyEnumType as Body,
			Declaration::BlockDeclaration as Declaration,
		},
		Folder::{
			Argument,
			Composition,
			DeclareFolder as Folder,
			Hole,
			Strip_Paren,
			Substitute,
		},
		Index::DeclareIndex as Index,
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

use crate::Support::{
	Parse::Fn as Parse,
	Pieces::Fn as Pieces,
	Punct::Fn as Punct,
	Split::Fn as Split,
	Word::Fn as Word,
};
