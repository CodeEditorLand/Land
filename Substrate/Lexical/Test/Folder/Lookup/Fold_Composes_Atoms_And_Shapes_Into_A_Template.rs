//! # Lexical::Test::Folder::Fold_Composes_Atoms_And_Shapes_Into_A_Template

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

#[test]
fn Fn() {
	let Parsed = Parse(
		r#"
		atom Key(Key) = quote { #Input.get(#Key) };
		shape Inner(X) = X |> Key("inner");
		shape Outer(X, K) = X |> Inner |> Key(K);
	"#,
	);

	let (Atom, Shape) = Split(&Parsed);

	let Folder = Folder::New(&Atom, &Shape);

	assert_eq!(
		Render::Text::Fn(&Folder.Fold(Shape[0]).expect("inner folds")),
		"(#X).get(\"inner\")"
	);

	assert_eq!(
		Render::Text::Fn(&Folder.Fold(Shape[1]).expect("outer folds")),
		"(#X).get(\"inner\").get(#K)"
	);
}
