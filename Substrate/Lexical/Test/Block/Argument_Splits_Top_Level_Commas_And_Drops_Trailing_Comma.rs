//! # Lexical::Test::Block::Argument_Splits_Top_Level_Commas_And_Drops_Trailing_Comma: argument splits top level commas and drops trailing comma

#[test]
fn Fn() {
	let Trailing = Argument::Fn(&Group_Pieces("Foo(a, b, f(x, y),)"));

	assert_eq!(Trailing.len(), 3);

	assert_eq!(Render::Text::Fn(&Trailing[0]), "a");

	assert_eq!(Render::Text::Fn(&Trailing[1]), "b");

	assert_eq!(Render::Text::Fn(&Trailing[2]), "f(x,y)");

	assert_eq!(Argument::Fn(&Group_Pieces("Foo(a, b)")).len(), 2);

	assert!(Argument::Fn(&Group_Pieces("Foo()")).is_empty());

	let Leading = Argument::Fn(&Group_Pieces("Foo(a,,b)"));

	assert_eq!(Leading.len(), 3);

	assert!(Leading[1].is_empty());
}

use proc_macro2::{Span, TokenStream};
use Lexical::{
	Declare::{
		Block as Block_Module,
		Block::{Argument, Body::BlockBodyEnumType as Body},
		Cursor,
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

use crate::Support::{GroupPieces::Fn as Group_Pieces, Pieces::Fn as Pieces};
