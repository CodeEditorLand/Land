//! # Lexical::Test::Folder::Fold_Composes_Atoms_And_Shapes_Into_A_Template: fold composes atoms and shapes into a template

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
