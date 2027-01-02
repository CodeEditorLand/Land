//! # Composite::Test::Export::Export_Check_Refuses_Bad_Declarations: export check refuses bad declarations

#[test]
fn Fn() {
	let mut Empty = Sample();

	Empty.Schema.clear();

	assert!(Empty.Check().is_err(), "empty schema must be refused");

	let mut Wrong = Sample();

	Wrong.ID = String::from("Water/transform");

	assert!(Wrong.Check().is_err(), "id outside owner must be refused");

	let mut No_Dot = Sample();

	No_Dot.Dialect = String::from("rest");

	assert!(No_Dot.Check().is_err(), "dialect without dot must be refused");

	let mut No_Operation = Sample();

	No_Operation.Operation.clear();

	assert!(No_Operation.Check().is_err(), "empty operation must be refused");

	let mut Duplicate = Sample();

	Duplicate.Provides.push(String::from("transform"));

	assert!(Duplicate.Check().is_err(), "duplicate provides must be refused");

	let mut Pipe_Schema = Sample();

	Pipe_Schema.Schema = String::from("Composite|Assembly");

	assert!(Pipe_Schema.Check().is_err(), "pipe in schema must be refused");

	let mut Comma_Input = Sample();

	Comma_Input.Inputs.push(String::from("a,b"));

	assert!(Comma_Input.Check().is_err(), "comma in input must be refused");

	let mut Newline_Source = Sample();

	Newline_Source.Source = String::from("Export.rs\nnext");

	assert!(
		Newline_Source.Check().is_err(),
		"newline in source must be refused"
	);

	assert!(Export::Parse("Rest/transform|Rest|rest.assembly").is_none());
}

use Composite::Vocabulary::Export::Export::ExportExport as Export;

use crate::Support::Sample::Fn as Sample;
