//! # Lexical::Test::Table::Expand_Calls_And_Pipes_Produce_The_Same_Template: expand calls and pipes produce the same template

#[test]
fn Fn() {
	let Table = Compile_Source(
		r#"
		atom Get(Key) = quote { #Input.get(#Key) };
		shape Read(X, Key) = X |> Get(Key);
		shape Zero() = quote { z };
	"#,
	);

	let Call = Lexical::Pipeline::Table::Expand::Fn(
		&Table,
		&Pieces("Read(Value, \"k\")"),
	)
	.expect("call expands");

	assert_eq!(Render::Text::Fn(&Call), "(Value).get(\"k\")");

	assert_eq!(
		Render::Text::Fn(
			&Lexical::Pipeline::Table::Expand::Fn(
				&Table,
				&Pieces("Read(Value, \"k\",)"),
			)
			.expect("trailing comma expands")
		),
		"(Value).get(\"k\")"
	);

	assert_eq!(
		Render::Text::Fn(
			&Lexical::Pipeline::Table::Expand::Fn(
				&Table,
				&Pieces("Value |> Get(\"k\")"),
			)
			.expect("bar pipe expands")
		),
		Render::Text::Fn(&Call)
	);

	assert_eq!(
		Render::Text::Fn(
			&Lexical::Pipeline::Table::Expand::Fn(
				&Table,
				&Pieces("Value |> Read(\"k\")"),
			)
			.expect("shape step expands")
		),
		Render::Text::Fn(&Call)
	);

	assert_eq!(
		Render::Text::Fn(
			&Lexical::Pipeline::Table::Expand::Fn(
				&Table,
				&Pieces("Value Then Read(\"k\")"),
			)
			.expect("then pipe expands")
		),
		Render::Text::Fn(&Call)
	);

	assert_eq!(
		Render::Text::Fn(
			&Expand::Fn::Fn(&Table, &Pieces("Read(Value, \"k\")"))
				.expect("direct expand")
		),
		Render::Text::Fn(&Call)
	);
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
