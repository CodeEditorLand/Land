//! # Composite::Test::Export::Export_Check_Refuses_Bad_Declarations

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

	assert!(Export::Parse("Rest/transform|Rest|rest.assembly").is_none());
}

use Composite::Vocabulary::Export::Export::Struct as Export;

use crate::Support::Sample::Fn as Sample;
