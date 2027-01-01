//! # Syntactic::Test::Machine::Append_Builds_Typed_Declaration_And_Raw_Expression: typed append and raw expression paths
//!
//! ## Contract
//!
//! - A new declaration appended by `Machine::Render` is built as an OXC AST
//!   declaration and printed by OXC codegen, with no `= 0` stub left behind.
//! - A `Raw` value carrying a TypeScript-valid conditional expression parses
//!   through the shared `Parse::Expression::Fn` boundary, renders in
//!   initializer position and round-trips.

#[test]
fn Fn() {

	let mut Machine = Machine::Read("export const Existing = 1;\n")
		.expect("reads the source");

	Machine
		.Compose(
			"Added",

			Value::Object(vec![(
				String::from("Key"),

				Value::String(String::from("Value")),
			)]),
		)
		.expect("composes an object value");

	Machine
		.Compose(
			"Conditional",

			Value::Raw(String::from(
				"typeof globalThis === \"object\" ? 1 : 2",
			)),
		)
		.expect("composes a raw conditional expression");

	Machine.Validate().expect("validates the composed model");

	Machine.Render().expect("renders the typed declarations");

	let Output = &Machine.Output;

	assert!(
		Output.contains("export const Added = { \"Key\": \"Value\" };"),

		"the appended declaration is built and printed by OXC: {Output}"
	);

	assert!(
		Output.contains(
			"export const Conditional = typeof globalThis === \"object\" ? 1 : 2;"
		),

		"the raw conditional renders in initializer position: {Output}"
	);

	assert!(
		!Output.contains("= 0;"),

		"no stub initializer survives into the rendered source: {Output}"
	);
}

use Syntactic::TypeScript::{
	Machine::TypeScriptMachine as Machine,
	Model::Value::ModelValueEnum as Value,
};
