//! # Composite::Test::Dialect::Dialect_Text_Round_Trips: dialect text round trips

#[test]
fn Fn() {
	let Each = Sample();

	Each.Check().expect("sample checks");

	let Parsed = Dialect::Parse(&Each.Text()).expect("parse");

	assert_eq!(Each, Parsed);

	assert_eq!(Each.Digest(), Parsed.Digest());
}

use Composite::Vocabulary::{
	Dialect::Dialect::DialectDialect as Dialect,
	Version::Version::VersionVersion as Version,
};

use crate::Support::{Expected::Fn as Expected, Sample::Fn as Sample};
