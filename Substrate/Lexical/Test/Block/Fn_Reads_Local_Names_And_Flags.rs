//! # Lexical::Test::Block::Fn_Reads_Local_Names_And_Flags

#[test]
fn Fn() {
	let Named =
		Block_Module::Fn::Fn(&Pieces("local V atom A() = quote { x };"))
			.expect("named local parses");

	assert!(Named.Local);

	assert_eq!(Named.Name.as_deref(), Some("V"));

	assert_eq!(Named.Entry.len(), 1);

	assert!(Named.Entry[0].Is_Atom);

	let Unnamed =
		Block_Module::Fn::Fn(&Pieces("local shape S(X) = quote { x };"))
			.expect("unnamed local parses");

	assert!(Unnamed.Local);

	assert_eq!(Unnamed.Name, None);

	assert_eq!(Unnamed.Entry.len(), 1);

	assert!(!Unnamed.Entry[0].Is_Atom);

	let Plain = Block_Module::Fn::Fn(&Pieces("atom A() = quote { x };"))
		.expect("plain parses");

	assert!(!Plain.Local);

	assert_eq!(Plain.Name, None);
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
