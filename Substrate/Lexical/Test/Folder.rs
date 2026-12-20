//! # Lexical::Test::Folder: shape folding, lookup and substitution helpers
//!
//! ## Contract
//!
//! - `Index` MUST find atoms by name and arity and shapes by name.
//! - `Folder::Fold` MUST fold pipes into templates and refuse bad starts,
//!   unknown steps, wrong arity, cycles and zero-parameter shape steps.
//! - `Folder::Argument`, `Composition`, `Hole`, `Strip_Paren` and `Substitute`
//!   MUST implement the documented substitution rules.
//!
//! ## Limits
//!
//! - Small synthetic declarations only; no authored lexicons.

#![allow(non_snake_case, non_camel_case_types, non_upper_case_globals)]

use proc_macro2::{Span, TokenStream};

use Lexical::{
	Block as Block_Module,
	Block::{Body, Declaration},
	Folder::{Argument, Composition, Folder, Hole, Strip_Paren, Substitute},
	Index::Index,
	Piece::{Delimiter, From_Stream, Group_Of, Kind, Leaf, Piece},
	Render,
};

fn Pieces(Source:&str) -> Vec<Piece> {

	From_Stream(Source.parse::<TokenStream>().expect("source lexes"))
}

fn Parse(Source:&str) -> Block_Module::Block {

	Block_Module::Fn(&Pieces(Source)).expect("block parses")
}

fn Word(Text:&str) -> Piece { Piece::Leaf(Leaf::Ident(Text)) }

fn Punct(Text:&str) -> Piece { Piece::Leaf(Leaf::Punct(Text)) }

fn Split(Block:&Block_Module::Block) -> (Vec<Declaration>, Vec<&Declaration>) {

	let Atom:Vec<Declaration> =
		Block.Entry.iter().filter(|Each| Each.Is_Atom).cloned().collect();

	let Shape:Vec<&Declaration> =
		Block.Entry.iter().filter(|Each| !Each.Is_Atom).collect();

	(Atom, Shape)
}

#[test]
fn Index_Finds_Atoms_By_Arity_And_Shapes_By_Name() {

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
		Index.Atom("A", 1).map(|Each| Each.Parameter.clone()),

		Some(vec![String::from("X")])
	);

	assert_eq!(
		Index.Atom("A", 2).map(|Each| Each.Parameter.clone()),

		Some(vec![String::from("X"), String::from("Y")])
	);

	assert!(Index.Atom("A", 0).is_none());

	assert!(Index.Atom("Missing", 0).is_none());

	assert!(Index.Shape("S").is_some());

	assert!(Index.Shape("A").is_none());
}

#[test]
fn Fold_Composes_Atoms_And_Shapes_Into_A_Template() {

	let Parsed = Parse(
		r#"
		atom Key(Key) = quote { #Input.get(#Key) };
		shape Inner(X) = X |> Key("inner");
		shape Outer(X, K) = X |> Inner |> Key(K);
	"#,
	);

	let (Atom, Shape) = Split(&Parsed);

	let Folder = Folder::New(&Atom, &Shape);

	let Inner = Folder.Fold(Shape[0]).expect("inner folds");

	assert_eq!(Render::Text(&Inner), "(#X).get(\"inner\")");

	let Outer = Folder.Fold(Shape[1]).expect("outer folds");

	assert_eq!(Render::Text(&Outer), "(#X).get(\"inner\").get(#K)");
}

#[test]
fn Fold_Refuses_Bad_Pipes_Unknown_Steps_And_Arity() {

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

#[test]
fn Fold_Refuses_Empty_Pipes_And_Non_Template_Atoms() {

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

#[test]
fn Argument_Turns_Enclosing_Parameters_Into_Holes() {

	let Shape = Declaration {
		Body:Body::Pipe(Vec::new()),

		Is_Atom:false,

		Name:String::from("S"),

		Parameter:vec![String::from("X"), String::from("Y")],
	};

	let Hole = Argument::Fn(&[Word("X")], &Shape);

	assert_eq!(Render::Text(&Hole), "#X");

	let Passed = Argument::Fn(&[Word("Other")], &Shape);

	assert_eq!(Render::Text(&Passed), "Other");

	let Compound = Argument::Fn(&Pieces("f(X)"), &Shape);

	assert_eq!(Render::Text(&Compound), "f(X)");

	let Spaced = Argument::Fn(
		&[
			Piece::Leaf(Leaf {
				Joint:false,

				Kind:Kind::Trivia,

				Span:Span::call_site(),

				Text:String::from(" "),
			}),

			Word("Y"),

			Piece::Leaf(Leaf {
				Joint:false,

				Kind:Kind::Trivia,

				Span:Span::call_site(),

				Text:String::from(" "),
			}),
		],

		&Shape,
	);

	assert_eq!(Render::Text(&Spaced), "#Y");
}

#[test]
fn Composition_Renders_Template_And_Pipe_Bodies() {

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

#[test]
fn Hole_Builds_The_Hash_Identifier_Pair() {

	let Pieces = Hole::Fn("Input");

	assert_eq!(Pieces.len(), 2);

	match &Pieces[0] {
		Piece::Leaf(Leaf) => {
			assert_eq!(Leaf.Kind, Kind::Punct);

			assert_eq!(Leaf.Text, "#");
		},

		_ => panic!("hole must start with punctuation"),
	}

	match &Pieces[1] {
		Piece::Leaf(Leaf) => {
			assert_eq!(Leaf.Kind, Kind::Ident);

			assert_eq!(Leaf.Text, "Input");
		},

		_ => panic!("hole must end with an identifier"),
	}

	assert_eq!(Render::Text(&Pieces), "#Input");
}

#[test]
fn Strip_Paren_Drops_One_Outer_Paren_Pair_Only() {

	let Inner = Piece::Group(Group_Of(Delimiter::Parenthesis, vec![Word("x")]));

	let Outer =
		Piece::Group(Group_Of(Delimiter::Parenthesis, vec![Inner.clone()]));

	let Stripped = Strip_Paren::Fn(&[Outer]);

	assert_eq!(Render::Text(&Stripped), "(x)");

	let Plain = Strip_Paren::Fn(&[Punct("("), Word("x"), Punct(")")]);

	assert_eq!(Render::Text(&Plain), "(x)");

	let Bracketed = Strip_Paren::Fn(&[Piece::Group(Group_Of(
		Delimiter::Bracket,

		vec![Word("x")],
	))]);

	assert_eq!(Render::Text(&Bracketed), "[x]");

	let Trimmed = Strip_Paren::Fn(&[
		Piece::Leaf(Leaf {
			Joint:false,

			Kind:Kind::Trivia,

			Span:Span::call_site(),

			Text:String::from(" "),
		}),

		Word("y"),

		Piece::Leaf(Leaf {
			Joint:false,

			Kind:Kind::Trivia,

			Span:Span::call_site(),

			Text:String::from(" "),
		}),
	]);

	assert_eq!(Render::Text(&Trimmed), "y");
}

#[test]
fn Substitute_Replaces_Input_And_Arguments_And_Keeps_Unmatched_Hash() {

	let Template = Pieces("#Input.get(#Key)");

	let Output = Substitute::Fn(
		&Template,

		&[Word("value")],

		&[(String::from("Key"), vec![Word("k")])],

		None,
	);

	assert_eq!(Render::Text(&Output), "value.get(k)");

	let Nested = Substitute::Fn(
		&Pieces("f(#Input, #Key)"),

		&[Word("a")],

		&[(String::from("Key"), vec![Word("b")])],

		Some(Span::call_site()),
	);

	assert_eq!(Render::Text(&Nested), "f(a,b)");

	let Unmatched = Substitute::Fn(&Pieces("#Missing"), &[], &[], None);

	assert_eq!(Render::Text(&Unmatched), "#Missing");

	let Spaced = Substitute::Fn(
		&[
			Punct("#"),

			Piece::Leaf(Leaf {
				Joint:false,

				Kind:Kind::Trivia,

				Span:Span::call_site(),

				Text:String::from(" "),
			}),

			Word("Input"),
		],

		&[Word("x")],

		&[],

		None,
	);

	assert_eq!(Render::Text(&Spaced), "x");

	let Lone = Substitute::Fn(&[Punct("#")], &[], &[], None);

	assert_eq!(Render::Text(&Lone), "#");
}
