//! # Composite::Test::Version::Version_Compatibility_Checks_Patch_At_Equal_Minor: version compatibility checks patch at equal minor

#[test]
fn Fn() {
	let Consumer = Version::Parse("0.1.2").expect("parse");

	assert!(Consumer.Compatible_With(&Version::Parse("0.1.2").expect("parse")));

	assert!(Consumer.Compatible_With(&Version::Parse("0.1.3").expect("parse")));

	assert!(
		!Consumer.Compatible_With(&Version::Parse("0.1.1").expect("parse"))
	);

	assert!(
		Version::Parse("0.1")
			.expect("parse")
			.Compatible_With(&Version::Parse("0.1.0").expect("parse"))
	);

	assert!(
		!Version::Parse("0.1.1")
			.expect("parse")
			.Compatible_With(&Version::Parse("0.1").expect("parse"))
	);

	assert!(
		Version::Parse("0.1.9")
			.expect("parse")
			.Compatible_With(&Version::Parse("0.2.0").expect("parse"))
	);
}

use Composite::Vocabulary::Version::Version::VersionVersion as Version;
