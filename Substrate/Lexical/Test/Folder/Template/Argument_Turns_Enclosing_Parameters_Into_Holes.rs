//! # Lexical::Test::Folder::Argument_Turns_Enclosing_Parameters_Into_Holes

#[test]
fn Fn() {
	let Shape = Declaration {
		Body:Body::Pipe(Vec::new()),

		Is_Atom:false,

		Name:String::from("S"),

		Parameter:vec![String::from("X"), String::from("Y")],
	};

	assert_eq!(Render::Text::Fn(&Argument::Fn(&[Word("X")], &Shape)), "#X");

	assert_eq!(Render::Text::Fn(&Argument::Fn(&[Word("Other")], &Shape)), "Other");

	assert_eq!(Render::Text::Fn(&Argument::Fn(&Pieces("f(X)"), &Shape)), "f(X)");

	assert_eq!(
		Render::Text::Fn(&Argument::Fn(
			&[
				Piece::Leaf(Leaf {
					Joint:false,

					Kind:Kind::Trivia,

					Span:Span::call_site(),

					Text:String::from(" "),
				}),
				Word("Y"),
				Piece::Leaf(Leaf {
					Joint:false,

					Kind:Kind::Trivia,

					Span:Span::call_site(),

					Text:String::from(" "),
				}),
			],
			&Shape,
		)),
		"#Y"
	);
}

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
