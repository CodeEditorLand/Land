//! # Lexical::Test::Block::Fn_Refuses_Malformed_Declarations: fn refuses malformed declarations

#[test]
fn Fn() {
	for Source in [
		"foo A() = quote { x };",
		"atom A() quote { x };",
		"atom A() = quote { x }",
		"atom A[x] = quote { x };",
		"atom A(1) = quote { x };",
		"atom A(x y) = quote { x };",
		"shape S(X) = X |> 1;",
		"shape S(X) = ;",
	] {
		assert!(
			Block_Module::Fn::Fn(&Pieces(Source)).is_err(),
			"must refuse `{Source}`"
		);
	}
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
