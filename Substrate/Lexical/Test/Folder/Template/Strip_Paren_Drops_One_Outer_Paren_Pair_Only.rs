//! # Lexical::Test::Folder::Strip_Paren_Drops_One_Outer_Paren_Pair_Only: strip paren drops one outer paren pair only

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
		Render::Text::Fn(&Strip_Paren::Fn(&[
			Punct("("),
			Word("x"),
			Punct(")")
		])),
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
				Joint: false,

				Kind: Kind::Trivia,

				Span: Span::call_site(),

				Text: String::from(" "),
			}),
			Word("y"),
			Piece::Leaf(Leaf {
				Joint: false,

				Kind: Kind::Trivia,

				Span: Span::call_site(),

				Text: String::from(" "),
			}),
		])),
		"y"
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
