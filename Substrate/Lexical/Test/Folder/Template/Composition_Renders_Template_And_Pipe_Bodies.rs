//! # Lexical::Test::Folder::Composition_Renders_Template_And_Pipe_Bodies: composition renders template and pipe bodies

#[test]
fn Fn() {
	let Parsed = Parse(
		r#"
		shape Template(X) = quote { #X };
		shape Pipe(X) = X |> A |> B("k", f(x));
	"#,
	);

	let (_, Shape) = Split(&Parsed);

	assert_eq!(Composition::Fn(&Shape[0].Body.Body), "template");

	assert_eq!(
		Composition::Fn(&Shape[1].Body.Body),
		"X |> A |> B(\"k\", f(x))"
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
