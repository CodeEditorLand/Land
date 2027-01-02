//! # Lexical::Test::Folder::Index_Finds_Atoms_By_Arity_And_Shapes_By_Name: index finds atoms by arity and shapes by name

#[test]
fn Fn() {
	let Parsed = Parse(
		r#"
		atom A(X) = quote { #X };
		atom A(X, Y) = quote { #X + #Y };
		shape S(X) = quote { #X };
	"#,
	);

	let (Atom, Shape) = Split(&Parsed);

	let Index = Index::New(&Atom, &Shape);

	assert_eq!(Index.Atom.get("A").map(|List| List.len()), Some(2));

	assert_eq!(
		Index.Atom("A", 1).map(|Each| Each.Body.Parameter.clone()),
		Some(vec![String::from("X")])
	);

	assert_eq!(
		Index.Atom("A", 2).map(|Each| Each.Body.Parameter.clone()),
		Some(vec![String::from("X"), String::from("Y")])
	);

	assert!(Index.Atom("A", 0).is_none());

	assert!(Index.Atom("Missing", 0).is_none());

	assert!(Index.Shape("S").is_some());

	assert!(Index.Shape("A").is_none());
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
