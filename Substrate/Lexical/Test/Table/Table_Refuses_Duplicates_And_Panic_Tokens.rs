//! # Lexical::Test::Table::Table_Refuses_Duplicates_And_Panic_Tokens: table refuses duplicates and panic tokens

#[test]
fn Fn() {
	let Duplicate_Shape = Compile::Fn::Fn(
		"L! { shape A(X) = quote { #X }; shape A(Y) = quote { #Y }; }",
	)
	.expect_err("duplicate shape refused");

	assert!(
		Duplicate_Shape.contains("shape `A` is declared more than once"),
		"{Duplicate_Shape}"
	);

	let Duplicate_Atom = Compile::Fn::Fn(
		"L! { atom A(X) = quote { #X }; atom A(Y) = quote { #Y }; }",
	)
	.expect_err("duplicate atom refused");

	assert!(
		Duplicate_Atom
			.contains("atom `A` with 1 parameters is declared more than once"),
		"{Duplicate_Atom}"
	);

	assert_eq!(
		Compile::Fn::Fn(
			"L! { atom A(X) = quote { #X }; atom A(X, Y) = quote { #X + #Y }; }",
		)
		.expect("different atom arities are allowed")
		.Body
		.Atom
		.len(),
		2
	);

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
		let Why = Compile::Fn::Fn(&format!("L! {{ {Source} }}"))
			.expect_err("must refuse");

		assert!(Why.contains("forbidden panic token"), "{Source}: {Why}");
	}

	assert_eq!(
		Compile_Source(
			r#"
		atom Fatal() = quote { panic!() };
		atom Invariant() = quote { x.unwrap() };
		atom Safe() = quote { x.unwrap_or(1) };
	"#,
		)
		.Body
		.Atom
		.len(),
		3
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
