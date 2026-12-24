//! # Composite::Test::Version::Version_Compatibility_Requires_Same_Major

use Composite::Vocabulary::Version::Version::Struct as Version;

#[test]
fn Fn() {
	let Consumer = Version::Parse("0.1").expect("parse");

	assert!(Consumer.Compatible_With(&Version::Parse("0.1").expect("parse")));

	assert!(Consumer.Compatible_With(&Version::Parse("0.2").expect("parse")));

	assert!(!Consumer.Compatible_With(&Version::Parse("0.0").expect("parse")));

	assert!(!Consumer.Compatible_With(&Version::Parse("1.1").expect("parse")));
}
