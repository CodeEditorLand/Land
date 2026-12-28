//! # Syntactic::Test::Machine::Read_Collects_Type_Annotations: declared type text is part of the inventory

#[test]
fn Fn() {

	let Read = Machine::Read(
		"export const Count: number = 1;\n\nconst Label: string = \"x\";\n\nconst Plain = 1;\n",
	)
	.expect("reads the module inventory");

	assert_eq!(
		Read.Model.Find("Count").and_then(|Each| Each.Type.clone()),

		Some(String::from("number"))
	);

	assert_eq!(
		Read.Model.Find("Label").and_then(|Each| Each.Type.clone()),

		Some(String::from("string"))
	);

	assert_eq!(
		Read.Model.Find("Plain").and_then(|Each| Each.Type.clone()),

		None
	);
}

use Syntactic::TypeScript::Machine::Struct as Machine;
