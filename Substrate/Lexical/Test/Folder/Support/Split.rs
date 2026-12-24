//! # Lexical::Test::Folder::Support::Split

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

pub fn Fn(Block:&Block_Module::Struct) -> (Vec<Declaration>, Vec<&Declaration>) {
	(
		{
			let Eliminated:Vec<Declaration> = Block
				.Entry
				.iter()
				.filter(|Each| Each.Is_Atom)
				.cloned()
				.collect();

			Eliminated
		},
		{
			let Eliminated:Vec<&Declaration> =
				Block.Entry.iter().filter(|Each| !Each.Is_Atom).collect();

			Eliminated
		},
	)
}
