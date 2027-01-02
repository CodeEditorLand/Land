//! # Lexical::Test::Folder::Argument_Turns_Enclosing_Parameters_Into_Holes: argument turns enclosing parameters into holes

#[test]
fn Fn() {
	let Shape = Block_Module::Declaration::New::Fn(
		false,
		String::from("S"),
		vec![String::from("X"), String::from("Y")],
		Body::Pipe(Vec::new()),
	);

	assert_eq!(Render::Text::Fn(&Argument::Fn(&[Word("X")], &Shape)), "#X");

	assert_eq!(
		Render::Text::Fn(&Argument::Fn(&[Word("Other")], &Shape)),
		"Other"
	);

	assert_eq!(
		Render::Text::Fn(&Argument::Fn(&Pieces("f(X)"), &Shape)),
		"f(X)"
	);

	assert_eq!(
		Render::Text::Fn(&Argument::Fn(
			&[
				Piece::Leaf(Leaf {
					Joint: false,

					Kind: Kind::Trivia,

					Span: Span::call_site(),

					Text: String::from(" "),
				}),
				Word("Y"),
				Piece::Leaf(Leaf {
					Joint: false,

					Kind: Kind::Trivia,

					Span: Span::call_site(),

					Text: String::from(" "),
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
