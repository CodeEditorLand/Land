//! # Lexical::Test::Folder::Fold_Refuses_Bad_Pipes_Unknown_Steps_And_Arity: fold refuses bad pipes unknown steps and arity

#[test]
fn Fn() {
	let Parsed = Parse(
		r#"
		atom Key(Key) = quote { #Input.get(#Key) };
		atom Plain() = quote { plain };
		shape NoStart(X) = Y |> Key("k");
		shape ArgStart(X) = X(1) |> Key("k");
		shape Unknown(X) = X |> Missing;
		shape WrongAtom(X) = X |> Key("a", "b");
		shape Inner(X, Y) = X |> Key(Y);
		shape WrongShape(X) = X |> Inner("a", "b");
		shape Empty() = quote { e };
		shape ZeroStep(X) = X |> Empty;
	"#,
	);

	let (Atom, Shape) = Split(&Parsed);

	let Folder = Folder::New(&Atom, &Shape);

	let By_Name = |Name: &str| {
		Shape
			.iter()
			.find(|Each| Each.Body.Name == Name)
			.copied()
			.expect("shape exists")
	};

	let Start = Folder.Fold(By_Name("NoStart")).expect_err("refused");

	assert!(Start.contains("must start with a parameter"), "{Start}");

	let Arg_Start = Folder.Fold(By_Name("ArgStart")).expect_err("refused");

	assert!(Arg_Start.contains("must start with a parameter"), "{Arg_Start}");

	let Unknown = Folder.Fold(By_Name("Unknown")).expect_err("refused");

	assert!(Unknown.contains("unknown atom or shape `Missing`"), "{Unknown}");

	let Wrong_Atom = Folder.Fold(By_Name("WrongAtom")).expect_err("refused");

	assert!(
		Wrong_Atom.contains("atom `Key` expects 1 arguments, got 2"),
		"{Wrong_Atom}"
	);

	let Wrong_Shape = Folder.Fold(By_Name("WrongShape")).expect_err("refused");

	assert!(
		Wrong_Shape.contains(
			"shape `Inner` expects 1 arguments after the input, got 2"
		),
		"{Wrong_Shape}"
	);

	let Zero = Folder.Fold(By_Name("ZeroStep")).expect_err("refused");

	assert!(Zero.contains("has no parameter to bind the pipe input"), "{Zero}");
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
