//! # Syntactic::Test::Library::TypeScript::parse_type_and_emit_const_helpers
//!
//! ## Contract
//!
//! - `Parse::Type::Fn` MUST parse one valid type text into an OXC `TSType` and
//!   refuse invalid type text with the structured `invalid type` message.
//! - `Emit::Const::Fn` MUST build a typed `const` declaration that prints
//!   through `Emit::Node::Fn` as `const <Name> = <Value>;` with one trailing
//!   newline.

#[test]
fn Fn() {

	let Allocator = Syntactic::TypeScript::Oxc::Allocator::default();

	let Type = Syntactic::TypeScript::Parse::Type::Fn(
		&Allocator,

		"ReadonlyArray<string>",
	)
	.expect("a valid type text parses");

	let Printed = Syntactic::TypeScript::Emit::Node::Fn(
		&Type,

		Syntactic::TypeScript::Oxc::Codegen::Context::default()
			.with_typescript(),
	);

	assert!(
		Printed.contains("string"),

		"the parsed type prints through OXC: {Printed}"
	);

	let Invalid =
		Syntactic::TypeScript::Parse::Type::Fn(&Allocator, "not a type !!!");

	let Diagnostics = Invalid.expect_err("invalid type text is refused");

	assert_eq!(
		Diagnostics[0].Message, "invalid type `not a type !!!`",

		"the shared type boundary keeps the structured message"
	);

	let Builder =
		Syntactic::TypeScript::Oxc::Ast::builder::AstBuilder::new(&Allocator);

	let Value =
		Syntactic::TypeScript::Oxc::Ast::ast::Expression::new_numeric_literal(
			Syntactic::TypeScript::Oxc::SPAN,

			7.0,

			None,

			&Builder,
		);

	let Declaration =
		Syntactic::TypeScript::Emit::Const::Fn("Answer", Value, &Allocator);

	let Statement =
		Syntactic::TypeScript::Oxc::Ast::ast::Statement::from(Declaration);

	let Printed = Syntactic::TypeScript::Emit::Node::Fn(
		&Statement,

		Syntactic::TypeScript::Oxc::Codegen::Context::default()
			.with_typescript(),
	);

	assert_eq!(Printed, "const Answer = 7;\n");
}
