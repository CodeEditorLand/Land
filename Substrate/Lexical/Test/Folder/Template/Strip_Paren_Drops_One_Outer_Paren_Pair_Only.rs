//! # Lexical::Test::Folder::Strip_Paren_Drops_One_Outer_Paren_Pair_Only

#[test]
fn Fn() {
	assert_eq!(
		Render::Text::Fn(&Strip_Paren::Fn(&[Piece::Group(Group_Of(
			Delimiter::Parenthesis,
			vec![
				Piece::Group(Group_Of(Delimiter::Parenthesis, vec![Word("x")]))
					.clone()
			]
		))])),
		"(x)"
	);

	assert_eq!(
		Render::Text::Fn(&Strip_Paren::Fn(&[Punct("("), Word("x"), Punct(")")])),
		"(x)"
	);

	assert_eq!(
		Render::Text::Fn(&Strip_Paren::Fn(&[Piece::Group(Group_Of(
			Delimiter::Bracket,
			vec![Word("x")],
		))])),
		"[x]"
	);

	assert_eq!(
		Render::Text::Fn(&Strip_Paren::Fn(&[
			Piece::Leaf(Leaf {
				Joint:false,

				Kind:Kind::Trivia,

				Span:Span::call_site(),

				Text:String::from(" "),
			}),
			Word("y"),
			Piece::Leaf(Leaf {
				Joint:false,

				Kind:Kind::Trivia,

				Span:Span::call_site(),

				Text:String::from(" "),
			}),
		])),
		"y"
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
