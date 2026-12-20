//! # Lexical::Test::Table: compile, table, reference and expansion
//!
//! ## Contract
//!
//! - `Compile::All`/`Fn`/`Body` MUST read `L!` blocks, refuse unlexable or
//!   grammar-broken source and name a missing block.
//! - `Table::From_Block` MUST build atom/shape rows, refuse duplicates and
//!   panic tokens, and `Reference`/`Neutral`/`Merge` MUST preserve rows.
//! - `Table::Expand` MUST expand calls and pipes and refuse unknown steps,
//!   wrong arity, zero-parameter pipe shapes and trailing tokens.
//!
//! ## Limits
//!
//! - Fixed synthetic lexicons only; no authored Factory tables.

#![allow(non_snake_case, non_camel_case_types, non_upper_case_globals)]

use proc_macro2::TokenStream;

use Lexical::{Compile, Expand, Render, Table};

fn Pieces(Source:&str) -> Vec<Lexical::Piece::Piece> {

	Lexical::Piece::From_Stream(
		Source.parse::<TokenStream>().expect("source lexes"),
	)
}

fn Compile_Source(Source:&str) -> Table::Table {

	Compile::Fn(&format!("L! {{\n{Source}\n}}")).expect("compiles")
}

#[test]
fn Compile_All_And_Fn_Read_Blocks_In_Source_Order() {

	let Source = r#"
		fn Nested() {
			L! { atom First() = quote { first }; }
		}
		L! { atom Second() = quote { second }; shape S(X) = quote { #X }; }
	"#;

	let All = Compile::All(Source).expect("both blocks compile");

	assert_eq!(All.len(), 2);

	assert_eq!(All[0].Atom[0].Name, "First");

	assert_eq!(All[1].Atom[0].Name, "Second");

	assert_eq!(All[1].Shape[0].Name, "S");

	let First = Compile::Fn(Source).expect("first block");

	assert_eq!(First.Atom[0].Name, "First");

	let Empty = Compile::All("fn Nothing() {}").expect("no blocks is fine");

	assert!(Empty.is_empty());

	let Why = Compile::Fn("fn Nothing() {}").expect_err("must refuse");

	assert!(Why.contains("no `L! { ... }` block found"), "{Why}");

	let Lex = Compile::All("L! { \"").expect_err("must refuse");

	assert!(Lex.contains("lex error"), "{Lex}");

	let Bad =
		Compile::All("L! { not a declaration }").expect_err("must refuse");

	assert!(!Bad.is_empty());
}

#[test]
fn Compile_Body_Parses_One_Block_Without_A_File() {

	let Parsed =
		Compile::Body(&Pieces("atom A() = quote { a };")).expect("parses");

	assert_eq!(Parsed.Entry.len(), 1);

	assert_eq!(Parsed.Entry[0].Name, "A");

	assert!(Compile::Body(&Pieces("nonsense")).is_err());
}

#[test]
fn Table_Builds_Atom_Shape_Rows_And_Reference() {

	let Table = Compile_Source(
		r#"
		atom Key(Key) = quote { #Input.get(#Key) };
		shape Plain(X) = quote { #X };
		shape Piped(X) = X |> Key("k");
	"#,
	);

	assert!(!Table.Local);

	assert_eq!(Table.Name, None);

	assert_eq!(Table.Atom.len(), 1);

	assert_eq!(Table.Atom[0].Name, "Key");

	assert_eq!(Table.Atom[0].Parameter, vec![String::from("Key")]);

	assert_eq!(Render::Text(&Table.Atom[0].Template), "#Input.get(#Key)");

	assert_eq!(Table.Shape.len(), 2);

	assert_eq!(Table.Shape[0].ID, 1);

	assert_eq!(Table.Shape[0].Name, "Plain");

	assert_eq!(Table.Shape[0].Composition, "template");

	assert_eq!(Render::Text(&Table.Shape[0].Template), "#X");

	assert_eq!(Table.Shape[1].ID, 2);

	assert_eq!(Table.Shape[1].Name, "Piped");

	assert_eq!(Table.Shape[1].Composition, "X |> Key(\"k\")");

	assert_eq!(Render::Text(&Table.Shape[1].Template), "(#X).get(\"k\")");

	let Reference = Table.Reference();

	assert!(Reference.contains("`Plain`"), "{Reference}");

	assert!(Reference.contains("`Piped`"), "{Reference}");

	assert!(Reference.contains("template"), "{Reference}");

	assert!(Reference.contains("X |> Key(\"k\")"), "{Reference}");

	assert!(Reference.contains("Atom: Key(Key)"), "{Reference}");

	assert!(Reference.contains("Examples:"), "{Reference}");

	assert!(Reference.contains("- `T!(Plain(X))`"), "{Reference}");

	let Neutral = Table.Neutral();

	assert_eq!(Neutral.Shape.len(), 2);

	assert_eq!(Render::Text(&Neutral.Shape[1].Template), "(#X).get(\"k\")");
}

#[test]
fn Table_Refuses_Duplicates_And_Panic_Tokens() {

	let Duplicate_Shape = Compile::Fn(
		"L! { shape A(X) = quote { #X }; shape A(Y) = quote { #Y }; }",
	)
	.expect_err("duplicate shape refused");

	assert!(
		Duplicate_Shape.contains("shape `A` is declared more than once"),

		"{Duplicate_Shape}"
	);

	let Duplicate_Atom = Compile::Fn(
		"L! { atom A(X) = quote { #X }; atom A(Y) = quote { #Y }; }",
	)
	.expect_err("duplicate atom refused");

	assert!(
		Duplicate_Atom
			.contains("atom `A` with 1 parameters is declared more than once"),

		"{Duplicate_Atom}"
	);

	let Overload = Compile::Fn(
		"L! { atom A(X) = quote { #X }; atom A(X, Y) = quote { #X + #Y }; }",
	)
	.expect("different atom arities are allowed");

	assert_eq!(Overload.Atom.len(), 2);

	for Source in [
		"atom A() = quote { x.unwrap() };",

		"atom A() = quote { x.expect(\"y\") };",

		"atom A() = quote { panic!() };",

		"atom A() = quote { todo!() };",

		"atom A() = quote { unimplemented!() };",

		"atom A() = quote { unreachable!() };",

		"atom A() = quote { f(x.unwrap_err()) };",

		"shape S(X) = X |> A(x.expect(\"y\"));",
	] {
		let Why = Compile::Fn(&format!("L! {{ {Source} }}"))
			.expect_err("must refuse");

		assert!(Why.contains("forbidden panic token"), "{Source}: {Why}");
	}

	let Allowed = Compile_Source(
		r#"
		atom Fatal() = quote { panic!() };
		atom Invariant() = quote { x.unwrap() };
		atom Safe() = quote { x.unwrap_or(1) };
	"#,
	);

	assert_eq!(Allowed.Atom.len(), 3);
}

#[test]
fn Table_Merge_Lets_Local_Rows_Shadow_Base_By_Name() {

	let Base = Compile_Source(
		r#"
		atom Base() = quote { base };
		atom Shared() = quote { base };
		shape Shared(X) = quote { base };
		shape Base_Only(X) = quote { #X };
	"#,
	);

	let Local = Compile_Source(
		r#"
		local V
		atom Local() = quote { local };
		atom Shared() = quote { local };
		shape Shared(X) = quote { local };
		shape Local_Only(X) = quote { #X };
	"#,
	);

	let Merged = Base.Merge(&Local);

	assert!(Merged.Local);

	assert_eq!(Merged.Name.as_deref(), Some("V"));

	let Atom_Names:Vec<&str> =
		Merged.Atom.iter().map(|Each| Each.Name.as_str()).collect();

	assert_eq!(Atom_Names, vec!["Local", "Shared", "Base"]);

	assert_eq!(Render::Text(&Merged.Atom[1].Template), "local");

	let Shape_Names:Vec<&str> =
		Merged.Shape.iter().map(|Each| Each.Name.as_str()).collect();

	assert_eq!(Shape_Names, vec!["Shared", "Local_Only", "Base_Only"]);

	assert_eq!(Merged.Shape[0].ID, 1);

	assert_eq!(Merged.Shape[1].ID, 2);

	assert_eq!(Merged.Shape[2].ID, 3);

	assert_eq!(Render::Text(&Merged.Shape[0].Template), "local");
}

#[test]
fn Expand_Calls_And_Pipes_Produce_The_Same_Template() {

	let Table = Compile_Source(
		r#"
		atom Get(Key) = quote { #Input.get(#Key) };
		shape Read(X, Key) = X |> Get(Key);
		shape Zero() = quote { z };
	"#,
	);

	let Call =
		Table.Expand(&Pieces("Read(Value, \"k\")")).expect("call expands");

	assert_eq!(Render::Text(&Call), "(Value).get(\"k\")");

	let Trailing = Table
		.Expand(&Pieces("Read(Value, \"k\",)"))
		.expect("trailing comma expands");

	assert_eq!(Render::Text(&Trailing), "(Value).get(\"k\")");

	let Bar =
		Table.Expand(&Pieces("Value |> Get(\"k\")")).expect("bar pipe expands");

	assert_eq!(Render::Text(&Bar), Render::Text(&Call));

	let Shape_Step = Table
		.Expand(&Pieces("Value |> Read(\"k\")"))
		.expect("shape step expands");

	assert_eq!(Render::Text(&Shape_Step), Render::Text(&Call));

	let Then = Table
		.Expand(&Pieces("Value Then Read(\"k\")"))
		.expect("then pipe expands");

	assert_eq!(Render::Text(&Then), Render::Text(&Call));

	let Direct = Expand::Fn(&Table, &Pieces("Read(Value, \"k\")"))
		.expect("direct expand");

	assert_eq!(Render::Text(&Direct), Render::Text(&Call));
}

#[test]
fn Expand_Refuses_Unknown_Names_Wrong_Arity_And_Malformed_Pipes() {

	let Table = Compile_Source(
		r#"
		atom Get(Key) = quote { #Input.get(#Key) };
		shape Read(X, Key) = X |> Get(Key);
		shape Zero() = quote { z };
	"#,
	);

	let Unknown =
		Table.Expand(&Pieces("Nope(Value)")).expect_err("unknown shape");

	assert!(Unknown.contains("unknown shape `Nope`"), "{Unknown}");

	assert!(Unknown.contains("Read"), "{Unknown}");

	let Arity =
		Table.Expand(&Pieces("Read(Value)")).expect_err("wrong call arity");

	assert!(
		Arity.contains("shape `Read` expects 2 arguments, got 1"),

		"{Arity}"
	);

	let Pipe_Unknown =
		Table.Expand(&Pieces("Value |> Nope")).expect_err("unknown pipe step");

	assert!(
		Pipe_Unknown.contains("unknown atom or shape `Nope`"),

		"{Pipe_Unknown}"
	);

	let Atom_Arity = Table
		.Expand(&Pieces("Value |> Get(\"a\", \"b\")"))
		.expect_err("wrong atom arity");

	assert!(
		Atom_Arity.contains("atom `Get` expects 1 arguments, got 2"),

		"{Atom_Arity}"
	);

	let Shape_Arity = Table
		.Expand(&Pieces("Value |> Read(\"a\", \"b\")"))
		.expect_err("wrong shape arity");

	assert!(
		Shape_Arity.contains(
			"shape `Read` expects 1 arguments after the input, got 2"
		),

		"{Shape_Arity}"
	);

	let Zero = Table
		.Expand(&Pieces("Value |> Zero"))
		.expect_err("zero-parameter shape step");

	assert!(Zero.contains("has no parameter to bind the pipe input"), "{Zero}");

	let Empty_Step =
		Table.Expand(&Pieces("Value |> ")).expect_err("missing step");

	assert!(Empty_Step.contains("expected a pipe step name"), "{Empty_Step}");

	let Trailing = Table
		.Expand(&Pieces("Value |> Get(\"k\") extra"))
		.expect_err("trailing tokens");

	assert!(Trailing.contains("trailing tokens after the pipe"), "{Trailing}");

	let Bad_Group = Table
		.Expand(&Pieces("Value |> Get[\"k\"]"))
		.expect_err("non-paren arguments");

	assert!(
		Bad_Group.contains("arguments must be in `( ... )`"),

		"{Bad_Group}"
	);

	let Bare =
		Table.Expand(&Pieces("Value")).expect_err("neither call nor pipe");

	assert!(Bare.contains("takes one shape call"), "{Bare}");
}
