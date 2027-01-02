//! # Lexical::Test::Table::Expand_Refuses_Unknown_Names_Wrong_Arity_And_Malformed_Pipes: expand refuses unknown names wrong arity and malformed pipes

#[test]
fn Fn() {
	let Table = Compile_Source(
		r#"
		atom Get(Key) = quote { #Input.get(#Key) };
		shape Read(X, Key) = X |> Get(Key);
		shape Zero() = quote { z };
	"#,
	);

	let Unknown =
		Lexical::Pipeline::Table::Expand::Fn(&Table, &Pieces("Nope(Value)"))
			.expect_err("unknown shape");

	assert!(Unknown.contains("unknown shape `Nope`"), "{Unknown}");

	assert!(Unknown.contains("Read"), "{Unknown}");

	let Arity =
		Lexical::Pipeline::Table::Expand::Fn(&Table, &Pieces("Read(Value)"))
			.expect_err("wrong call arity");

	assert!(
		Arity.contains("shape `Read` expects 2 arguments, got 1"),
		"{Arity}"
	);

	let Pipe_Unknown =
		Lexical::Pipeline::Table::Expand::Fn(&Table, &Pieces("Value |> Nope"))
			.expect_err("unknown pipe step");

	assert!(
		Pipe_Unknown.contains("unknown atom or shape `Nope`"),
		"{Pipe_Unknown}"
	);

	let Atom_Arity = Lexical::Pipeline::Table::Expand::Fn(
		&Table,
		&Pieces("Value |> Get(\"a\", \"b\")"),
	)
	.expect_err("wrong atom arity");

	assert!(
		Atom_Arity.contains("atom `Get` expects 1 arguments, got 2"),
		"{Atom_Arity}"
	);

	let Shape_Arity = Lexical::Pipeline::Table::Expand::Fn(
		&Table,
		&Pieces("Value |> Read(\"a\", \"b\")"),
	)
	.expect_err("wrong shape arity");

	assert!(
		Shape_Arity.contains(
			"shape `Read` expects 1 arguments after the input, got 2"
		),
		"{Shape_Arity}"
	);

	let Zero =
		Lexical::Pipeline::Table::Expand::Fn(&Table, &Pieces("Value |> Zero"))
			.expect_err("zero-parameter shape step");

	assert!(Zero.contains("has no parameter to bind the pipe input"), "{Zero}");

	let Empty_Step =
		Lexical::Pipeline::Table::Expand::Fn(&Table, &Pieces("Value |> "))
			.expect_err("missing step");

	assert!(Empty_Step.contains("expected a pipe step name"), "{Empty_Step}");

	let Trailing = Lexical::Pipeline::Table::Expand::Fn(
		&Table,
		&Pieces("Value |> Get(\"k\") extra"),
	)
	.expect_err("trailing tokens");

	assert!(Trailing.contains("trailing tokens after the pipe"), "{Trailing}");

	let Bad_Group = Lexical::Pipeline::Table::Expand::Fn(
		&Table,
		&Pieces("Value |> Get[\"k\"]"),
	)
	.expect_err("non-paren arguments");

	assert!(
		Bad_Group.contains("arguments must be in `( ... )`"),
		"{Bad_Group}"
	);

	let Bare = Lexical::Pipeline::Table::Expand::Fn(&Table, &Pieces("Value"))
		.expect_err("neither call nor pipe");

	assert!(Bare.contains("takes one shape call"), "{Bare}");
}

use proc_macro2::TokenStream;
use Lexical::{
	Lexeme::Render,
	Pipeline::{Compile, Expand, Table},
};

use crate::Support::{
	CompileSource::Fn as Compile_Source,
	Pieces::Fn as Pieces,
};
