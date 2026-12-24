//! # Lexical::Test::Folder::Composition_Renders_Template_And_Pipe_Bodies

#[test]
fn Fn() {
	let Parsed = Parse(
		r#"
		shape Template(X) = quote { #X };
		shape Pipe(X) = X |> A |> B("k", f(x));
	"#,
	);

	let (_, Shape) = Split(&Parsed);

	assert_eq!(Composition::Fn(&Shape[0].Body), "template");

	assert_eq!(Composition::Fn(&Shape[1].Body), "X |> A |> B(\"k\", f(x))");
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
