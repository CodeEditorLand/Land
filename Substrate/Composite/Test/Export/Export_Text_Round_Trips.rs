//! # Composite::Test::Export::Export_Text_Round_Trips

use Composite::Vocabulary::Export::Export::Struct as Export;

use crate::Support::Sample::Fn as Sample;

#[test]
fn Fn() {
	let Each = Sample();

	Each.Check().expect("sample checks");

	let Parsed = Export::Parse(&Each.Text()).expect("parse");

	assert_eq!(Each, Parsed);

	assert_eq!(Each.Digest(), Parsed.Digest());
}
