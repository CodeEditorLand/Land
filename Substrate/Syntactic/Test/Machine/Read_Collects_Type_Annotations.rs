//! # Syntactic::Test::Machine::Read_Collects_Type_Annotations: declared type text is part of the inventory

#[test]
fn Fn() {

	let Read = Machine::Read(
		"export const Count: number = 1;\n\nconst Label: string = \"x\";\n\nconst Plain = 1;\n",
	)
	.expect("reads the module inventory");

	assert_eq!(
		Syntactic::TypeScript::Model::Source::Find::Fn(&Read.Model, "Count")
			.and_then(|Each| Each.Body.Type.clone()),

		Some(String::from("number"))
	);

	assert_eq!(
		Syntactic::TypeScript::Model::Source::Find::Fn(&Read.Model, "Label")
			.and_then(|Each| Each.Body.Type.clone()),

		Some(String::from("string"))
	);

	assert_eq!(
		Syntactic::TypeScript::Model::Source::Find::Fn(&Read.Model, "Plain")
			.and_then(|Each| Each.Body.Type.clone()),

		None
	);
}

use Syntactic::TypeScript::Machine::TypeScriptMachine as Machine;
