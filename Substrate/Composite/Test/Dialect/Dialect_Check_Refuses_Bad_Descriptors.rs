//! # Composite::Test::Dialect::Dialect_Check_Refuses_Bad_Descriptors: dialect check refuses bad descriptors

#[test]
fn Fn() {
	let mut No_Dot = Sample();

	No_Dot.Name = String::from("rest");

	assert!(No_Dot.Check().is_err(), "name without dot must be refused");

	let mut No_Version = Sample();

	No_Version.Version.clear();

	assert!(No_Version.Check().is_err(), "empty version must be refused");

	let mut No_Operations = Sample();

	No_Operations.Operations.clear();

	assert!(No_Operations.Check().is_err(), "empty operations must be refused");

	let mut Duplicate = Sample();

	Duplicate.Operations.push(String::from("material"));

	assert!(Duplicate.Check().is_err(), "duplicate operations must be refused");

	let mut Whitespace = Sample();

	Whitespace.Operations.push(String::from("bad op"));

	assert!(Whitespace.Check().is_err(), "whitespace must be refused");

	let mut At_Name = Sample();

	At_Name.Name = String::from("rest@assembly");

	assert!(At_Name.Check().is_err(), "at-sign in name must be refused");

	let mut Pipe_Version = Sample();

	Pipe_Version.Version = String::from("0.1|x");

	assert!(Pipe_Version.Check().is_err(), "pipe in version must be refused");

	let mut Comma_Operation = Sample();

	Comma_Operation.Operations.push(String::from("a,b"));

	assert!(
		Comma_Operation.Check().is_err(),
		"comma in operation must be refused"
	);
}

use Composite::Vocabulary::{
	Dialect::Dialect::DialectDialect as Dialect,
	Version::Version::VersionVersion as Version,
};

use crate::Support::{Expected::Fn as Expected, Sample::Fn as Sample};
