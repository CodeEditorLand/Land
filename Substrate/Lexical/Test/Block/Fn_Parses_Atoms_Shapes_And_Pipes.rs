//! # Lexical::Test::Block::Fn_Parses_Atoms_Shapes_And_Pipes: fn parses atoms shapes and pipes

#[test]
fn Fn() {
	let Parsed = Block_Module::Fn::Fn(&Pieces(
		r#"
		atom Key(Key) = quote { #Input.get(#Key) };
		shape S(X) = X |> Key("k");
		shape T(X) = X Then Key("k");
	"#,
	))
	.expect("parses");

	assert!(!Parsed.Body.Local);

	assert_eq!(Parsed.Body.Name, None);

	assert_eq!(Parsed.Body.Entry.len(), 3);

	let Atom = &Parsed.Body.Entry[0];

	assert!(Atom.Body.Is_Atom);

	assert_eq!(Atom.Body.Name, "Key");

	assert_eq!(Atom.Body.Parameter, vec![String::from("Key")]);

	match &Atom.Body.Body {
		Body::Template(Template) => {
			assert_eq!(Render::Text::Fn(&Template), "#Input.get(#Key)");
		},

		_ => panic!("atom must be a template"),
	}

	for Each in &Parsed.Body.Entry[1..] {
		assert!(!Each.Body.Is_Atom);

		assert_eq!(Each.Body.Parameter, vec![String::from("X")]);

		match &Each.Body.Body {
			Body::Pipe(Steps) => {
				assert_eq!(Steps.len(), 2);

				assert_eq!(Steps[0].Name, "X");

				assert!(Steps[0].Argument.is_empty());

				assert_eq!(Steps[1].Name, "Key");

				assert_eq!(Steps[1].Argument.len(), 1);

				assert_eq!(Render::Text::Fn(&Steps[1].Argument[0]), "\"k\"");
			},

			_ => panic!("shape must be a pipe"),
		}
	}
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
