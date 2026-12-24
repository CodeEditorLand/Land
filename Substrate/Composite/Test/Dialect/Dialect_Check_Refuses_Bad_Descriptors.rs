//! # Composite::Test::Dialect::Dialect_Check_Refuses_Bad_Descriptors

use Composite::Vocabulary::{Dialect::Dialect::Struct as Dialect, Version::Version::Struct as Version};

use crate::Support::Sample::Fn as Sample;
use crate::Support::Expected::Fn as Expected;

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
}
