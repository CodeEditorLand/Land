//! # Syntactic::Test::Library::TypeScript::parse_type_and_emit_const_helpers: `Parse::Type::Fn` MUST parse one valid type text into an OXC `TSType` and refuse invalid type text with the structured `invalid type` message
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
		Diagnostics[0].Body.Message, "invalid type `not a type !!!`",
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

#[test]
fn Module_Composer_Renders_Typed_Sections() {
	use Syntactic::TypeScript::{Emit, Model};

	let Sections = vec![
		Emit::Section::Text("// header\n\n"),
		Emit::Section::Import(&["Notice"], "./Container.js", false),
		Emit::Section::Type_Alias(
			"Answer",
			true,
			Model::Type::TypeScriptModelEnum::Named(String::from("number")),
		),
		Emit::Section::Interface(
			"Row",
			true,
			&[],
			vec![Emit::Section::Member(
				"Value",
				Model::Type::TypeScriptModelEnum::Named(String::from("string")),
				false,
			)],
		),
		Emit::Section::Const(
			"COUNT",
			true,
			None,
			None,
			Model::Value::ModelValueEnum::Number(3.0),
		),
	];

	let Text = Emit::Module::Fn(Sections).expect("typed module renders");

	assert!(
		Text.contains("import { Notice } from \"./Container.js\";"),
		"{Text}"
	);

	assert!(Text.contains("export type Answer = number;"), "{Text}");

	assert!(Text.contains("export interface Row"), "{Text}");

	assert!(Text.contains("Value: string;"), "{Text}");

	assert!(Text.contains("export const COUNT = 3;"), "{Text}");

	let Duplicate = vec![
		Emit::Section::Type_Alias(
			"Same",
			true,
			Model::Type::TypeScriptModelEnum::Named(String::from("number")),
		),
		Emit::Section::Type_Alias(
			"Same",
			true,
			Model::Type::TypeScriptModelEnum::Named(String::from("string")),
		),
	];

	assert!(
		Emit::Module::Fn(Duplicate).is_err(),
		"duplicate declaration names are refused"
	);
}
