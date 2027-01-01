//! # Syntactic::Test::Machine::Round_Trips_References_Calls_And_Raw_Values: every buildable value kind round-trips

#[test]
fn Fn() {

	let mut Machine = Machine::Read("export const Existing = 1;\n")
		.expect("reads the source");

	Machine
		.Compose("Ref", Value::Reference(String::from("Existing")))
		.expect("composes a reference");

	Machine
		.Compose(
			"Call",

			Value::Call {
				Name:String::from("Pick"),

				Generic:vec![String::from("string")],

				Args:vec![
					Value::String(String::from("a")),
					Value::Reference(String::from("Existing")),
				],
			},
		)
		.expect("composes a generic call");

	Machine
		.Compose(
			"Raw",

			Value::Raw(String::from("{\"A\": 1, \"B\": [true, null]}")),
		)
		.expect("composes a raw expression");

	Machine
		.Compose(
			"Computed",

			Value::Object_Compact(vec![(
				String::from("[Existing]"),

				Value::String(String::from("x")),
			)]),
		)
		.expect("composes a computed object key");

	Machine
		.Compose(
			"Nested",

			Value::Array(vec![
				Value::Object(vec![
					(String::from("Raw"), Value::Raw(String::from("1 + 2"))),

					(
						String::from("Ref"),

						Value::Reference(String::from("Existing")),
					),
				]),

				Value::Call {
					Name:String::from("Pick"),

					Generic:vec![String::from("number")],

					Args:vec![Value::Number(1.0)],
				},
			]),
		)
		.expect("composes nested values");

	Machine.Validate().expect("validates the composed model");

	Machine.Render().expect("round-trips every composed value kind");

	assert!(Machine.Diff().expect("diffs the rendered source"));

	let Output = &Machine.Output;

	assert!(
		Output.contains("export const Ref = Existing;"),

		"the reference renders as a bare identifier: {Output}"
	);

	assert!(
		Output.contains("Pick<string>(\"a\", Existing)"),

		"the generic call keeps its type argument and arguments: {Output}"
	);

	assert!(
		Output.contains("\"A\": 1"),

		"the raw object renders through OXC: {Output}"
	);

	assert!(
		Output.contains("[Existing]: \"x\""),

		"the computed key stays computed: {Output}"
	);

	assert!(
		Output.contains("1 + 2"),

		"the nested raw expression renders through OXC: {Output}"
	);
}

use Syntactic::TypeScript::{
	Machine::TypeScriptMachine as Machine,
	Model::Value::ModelValueEnum as Value,
};
