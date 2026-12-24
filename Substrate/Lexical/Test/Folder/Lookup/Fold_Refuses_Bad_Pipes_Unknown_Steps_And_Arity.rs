//! # Lexical::Test::Folder::Fold_Refuses_Bad_Pipes_Unknown_Steps_And_Arity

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

	let By_Name = |Name:&str| {
		Shape
			.iter()
			.find(|Each| Each.Name == Name)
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
