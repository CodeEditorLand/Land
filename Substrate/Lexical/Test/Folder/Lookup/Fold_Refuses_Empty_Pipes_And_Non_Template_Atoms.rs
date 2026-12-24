//! # Lexical::Test::Folder::Fold_Refuses_Empty_Pipes_And_Non_Template_Atoms

#[test]
fn Fn() {
	let Empty = Declaration {
		Body:Body::Pipe(Vec::new()),

		Is_Atom:false,

		Name:String::from("Empty"),

		Parameter:vec![String::from("X")],
	};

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
