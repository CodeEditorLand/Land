//! # Composite::Test::Dialect::Dialect_Text_Round_Trips

#[test]
fn Fn() {
	let Each = Sample();

	Each.Check().expect("sample checks");

	let Parsed = Dialect::Parse(&Each.Text()).expect("parse");

	assert_eq!(Each, Parsed);

	assert_eq!(Each.Digest(), Parsed.Digest());
}

use Composite::Vocabulary::{Dialect::Dialect::Struct as Dialect, Version::Version::Struct as Version};

use crate::Support::Sample::Fn as Sample;
use crate::Support::Expected::Fn as Expected;
