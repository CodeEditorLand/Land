//! # Lexical::Test::Folder::Substitute_Replaces_Input_And_Arguments_And_Keeps_Unmatched_Hash: substitute replaces input and arguments and keeps unmatched hash

#[test]
fn Fn() {
	assert_eq!(
		Render::Text::Fn(&Substitute::Fn(
			&Pieces("#Input.get(#Key)"),
			&[Word("value")],
			&[(String::from("Key"), vec![Word("k")])],
			None,
		)),
		"value.get(k)"
	);

	assert_eq!(
		Render::Text::Fn(&Substitute::Fn(
			&Pieces("f(#Input, #Key)"),
			&[Word("a")],
			&[(String::from("Key"), vec![Word("b")])],
			Some(Span::call_site()),
		)),
		"f(a,b)"
	);

	assert_eq!(
		Render::Text::Fn(&Substitute::Fn(&Pieces("#Missing"), &[], &[], None)),
		"#Missing"
	);

	assert_eq!(
		Render::Text::Fn(&Substitute::Fn(
			&[
				Punct("#"),
				Piece::Leaf(Leaf {
					Joint: false,

					Kind: Kind::Trivia,

					Span: Span::call_site(),

					Text: String::from(" "),
				}),
				Word("Input"),
			],
			&[Word("x")],
			&[],
			None,
		)),
		"x"
	);

	assert_eq!(
		Render::Text::Fn(&Substitute::Fn(&[Punct("#")], &[], &[], None)),
		"#"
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
