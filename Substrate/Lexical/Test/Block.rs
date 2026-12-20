//! # Lexical::Test::Block: declaration grammar, argument splitting and cursor
//!
//! ## Contract
//!
//! - `Block::Fn` MUST parse `atom`/`shape` declarations, `local` names and
//!   `|>`/`Then` pipes, and refuse malformed kinds, bodies and parameters.
//! - `Block::Argument::Fn` MUST split top-level commas, preserve nested groups
//!   and drop a trailing comma rather than inventing an empty argument.
//! - `Cursor::Struct` MUST skip trivia on every look and step.
//!
//! ## Limits
//!
//! - Fixed source samples only; no exhaustive Rust token coverage.

#![allow(non_snake_case, non_camel_case_types, non_upper_case_globals)]

use proc_macro2::{Span, TokenStream};

use Lexical::{
	Block as Block_Module,
	Block::{Argument, Body},
	Cursor,
	Piece::{Delimiter, From_Stream, Group_Of, Kind, Leaf, Piece},
	Render,
};

fn Pieces(Source:&str) -> Vec<Piece> {

	From_Stream(Source.parse::<TokenStream>().expect("source lexes"))
}

fn Group_Pieces(Source:&str) -> Vec<Piece> {

	let Pieces = Pieces(Source);

	let Some(Piece::Group(Group)) = Pieces.get(1) else {
		panic!("expected a group after the call name");
	};

	Group.Pieces.clone()
}

#[test]
fn Fn_Parses_Atoms_Shapes_And_Pipes() {

	let Source = r#"
		atom Key(Key) = quote { #Input.get(#Key) };
		shape S(X) = X |> Key("k");
		shape T(X) = X Then Key("k");
	"#;

	let Parsed = Block_Module::Fn(&Pieces(Source)).expect("parses");

	assert!(!Parsed.Local);

	assert_eq!(Parsed.Name, None);

	assert_eq!(Parsed.Entry.len(), 3);

	let Atom = &Parsed.Entry[0];

	assert!(Atom.Is_Atom);

	assert_eq!(Atom.Name, "Key");

	assert_eq!(Atom.Parameter, vec![String::from("Key")]);

	match &Atom.Body {
		Body::Template(Template) => {
			assert_eq!(Render::Text(&Template), "#Input.get(#Key)");
		},

		_ => panic!("atom must be a template"),
	}

	for Each in &Parsed.Entry[1..] {
		assert!(!Each.Is_Atom);

		assert_eq!(Each.Parameter, vec![String::from("X")]);

		match &Each.Body {
			Body::Pipe(Steps) => {
				assert_eq!(Steps.len(), 2);

				assert_eq!(Steps[0].Name, "X");

				assert!(Steps[0].Argument.is_empty());

				assert_eq!(Steps[1].Name, "Key");

				assert_eq!(Steps[1].Argument.len(), 1);

				assert_eq!(Render::Text(&Steps[1].Argument[0]), "\"k\"");
			},

			_ => panic!("shape must be a pipe"),
		}
	}
}

#[test]
fn Fn_Reads_Local_Names_And_Flags() {

	let Named = Block_Module::Fn(&Pieces("local V atom A() = quote { x };"))
		.expect("named local parses");

	assert!(Named.Local);

	assert_eq!(Named.Name.as_deref(), Some("V"));

	assert_eq!(Named.Entry.len(), 1);

	assert!(Named.Entry[0].Is_Atom);

	let Unnamed = Block_Module::Fn(&Pieces("local shape S(X) = quote { x };"))
		.expect("unnamed local parses");

	assert!(Unnamed.Local);

	assert_eq!(Unnamed.Name, None);

	assert_eq!(Unnamed.Entry.len(), 1);

	assert!(!Unnamed.Entry[0].Is_Atom);

	let Plain = Block_Module::Fn(&Pieces("atom A() = quote { x };"))
		.expect("plain parses");

	assert!(!Plain.Local);

	assert_eq!(Plain.Name, None);
}

#[test]
fn Fn_Refuses_Malformed_Declarations() {

	for Source in [
		"foo A() = quote { x };",

		"atom A() quote { x };",

		"atom A() = quote { x }",

		"atom A[x] = quote { x };",

		"atom A(1) = quote { x };",

		"atom A(x y) = quote { x };",

		"shape S(X) = X |> 1;",

		"shape S(X) = ;",
	] {
		assert!(
			Block_Module::Fn(&Pieces(Source)).is_err(),

			"must refuse `{Source}`"
		);
	}
}

#[test]
fn Argument_Splits_Top_Level_Commas_And_Drops_Trailing_Comma() {

	let Trailing = Argument::Fn(&Group_Pieces("Foo(a, b, f(x, y),)"));

	assert_eq!(Trailing.len(), 3);

	assert_eq!(Render::Text(&Trailing[0]), "a");

	assert_eq!(Render::Text(&Trailing[1]), "b");

	assert_eq!(Render::Text(&Trailing[2]), "f(x,y)");

	let Plain = Argument::Fn(&Group_Pieces("Foo(a, b)"));

	assert_eq!(Plain.len(), 2);

	let Empty = Argument::Fn(&Group_Pieces("Foo()"));

	assert!(Empty.is_empty());

	let Leading = Argument::Fn(&Group_Pieces("Foo(a,,b)"));

	assert_eq!(Leading.len(), 3);

	assert!(Leading[1].is_empty());
}

#[test]
fn Cursor_Skips_Trivia_On_Every_Look_And_Step() {

	let Trivia = || {
		Piece::Leaf(Leaf {
			Joint:false,

			Kind:Kind::Trivia,

			Span:Span::call_site(),

			Text:String::from("  "),
		})
	};

	let Pieces = vec![
		Trivia(),

		Piece::Leaf(Leaf::Ident("atom")),

		Trivia(),

		Piece::Leaf(Leaf::Punct("(")),

		Piece::Group(Group_Of(
			Delimiter::Parenthesis,

			vec![Piece::Leaf(Leaf::Ident("x"))],
		)),

		Piece::Leaf(Leaf::Ident("tail")),
	];

	let mut Cursor = Cursor::Struct::New(&Pieces);

	assert_eq!(Cursor.Peek_Ident(), Some("atom"));

	assert!(matches!(
		Cursor.Peek_N(0),

		Some(Piece::Leaf(Leaf)) if Leaf.Kind == Kind::Ident && Leaf.Text == "atom"
	));

	assert!(matches!(
		Cursor.Peek_N(1),

		Some(Piece::Leaf(Leaf)) if Leaf.Kind == Kind::Punct && Leaf.Text == "("
	));

	assert!(matches!(Cursor.Peek_N(2), Some(Piece::Group(_))));

	assert!(Cursor.Peek_N(9).is_none());

	assert!(Cursor.Eat_Ident("atom"));

	assert!(!Cursor.Eat_Ident("atom"));

	assert!(Cursor.Peek_Text("("));

	assert!(Cursor.Eat_Text("("));

	let Group = Cursor.Eat_Group().expect("group");

	assert_eq!(Group.Delimiter, Delimiter::Parenthesis);

	assert_eq!(Render::Text(&Group.Pieces), "x");

	assert!(Cursor.Eat_Text("tail"));

	assert!(Cursor.Done());

	let Only = [Trivia()];

	let mut Only_Trivia = Cursor::Struct::New(&Only);

	assert!(Only_Trivia.Done());

	let mut Empty = Cursor::Struct::New(&[]);

	assert!(Empty.Peek().is_none());

	assert!(Empty.Next().is_none());
}
