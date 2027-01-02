//! # Lexical::Test::Folder::Fold_Refuses_Empty_Pipes_And_Non_Template_Atoms: fold refuses empty pipes and non template atoms

#[test]
fn Fn() {
	let Empty = Block_Module::Declaration::New::Fn(
		false,
		String::from("Empty"),
		vec![String::from("X")],
		Body::Pipe(Vec::new()),
	);

	let Empty_Shapes = [&Empty];

	let Folder = Folder::New(&[], &Empty_Shapes);

	let Why = Folder.Fold(&Empty).expect_err("refused");

	assert!(Why.contains("empty pipe"), "{Why}");

	let Non_Template = Parse(
		r#"
		atom A() = X |> B;
		shape S(X) = X |> A;
	"#,
	);

	let (Atom, Shape) = Split(&Non_Template);

	let Folder = Folder::New(&Atom, &Shape);

	let Why = Folder.Fold(Shape[0]).expect_err("refused");

	assert!(
		Why.contains("atom `A` must be a `quote { ... }` template"),
		"{Why}"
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
