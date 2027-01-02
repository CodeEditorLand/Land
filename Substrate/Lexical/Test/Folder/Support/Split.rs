//! # Lexical::Test::Folder::Support::Split: split a block's declarations into atom and non-atom lists

pub fn Fn(
	Block: &Block_Module::DeclareBlock,
) -> (Vec<Declaration>, Vec<&Declaration>) {
	(
		{
			let Eliminated: Vec<Declaration> = Block
				.Body
				.Entry
				.iter()
				.filter(|Each| Each.Body.Is_Atom)
				.cloned()
				.collect();

			Eliminated
		},
		{
			let Eliminated: Vec<&Declaration> = Block
				.Body
				.Entry
				.iter()
				.filter(|Each| !Each.Body.Is_Atom)
				.collect();

			Eliminated
		},
	)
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
	Word::Fn as Word,
};
