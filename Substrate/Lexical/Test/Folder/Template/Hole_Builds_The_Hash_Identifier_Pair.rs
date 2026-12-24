//! # Lexical::Test::Folder::Hole_Builds_The_Hash_Identifier_Pair

use proc_macro2::{Span, TokenStream};
use Lexical::{
	Declare::{
		Block as Block_Module,
		Block::{Body::Enum as Body, Declaration::Struct as Declaration},
		Folder::{
			Argument,
			Composition,
			Hole,
			Strip_Paren,
			Struct as Folder,
			Substitute,
		},
		Index::Struct as Index,
	},
	Lexeme::{
		Piece::{
			Convert::{From_Stream::Fn as From_Stream, Group_Of::Fn as Group_Of},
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

use crate::Support::Pieces::Fn as Pieces;
use crate::Support::Parse::Fn as Parse;
use crate::Support::Word::Fn as Word;
use crate::Support::Punct::Fn as Punct;
use crate::Support::Split::Fn as Split;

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
