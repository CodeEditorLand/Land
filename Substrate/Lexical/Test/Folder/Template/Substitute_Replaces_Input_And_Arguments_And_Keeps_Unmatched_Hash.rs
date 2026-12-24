//! # Lexical::Test::Folder::Substitute_Replaces_Input_And_Arguments_And_Keeps_Unmatched_Hash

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
					Joint:false,

					Kind:Kind::Trivia,

					Span:Span::call_site(),

					Text:String::from(" "),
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
