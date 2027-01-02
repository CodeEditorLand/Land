//! # Composite::Test::Version::Version_Text_Round_Trips: version text round trips

#[test]
fn Fn() {
	for Text in ["0.1", "1.2", "0.1.0", "1.2.3", "10.20.30"] {
		let Each = Version::Parse(Text).expect("valid version parses");

		Each.Check().expect("parsed version checks");

		assert_eq!(Text, Each.Text(), "text is canonical");

		let Parsed = Version::Parse(&Each.Text()).expect("text parses back");

		assert_eq!(Each, Parsed, "value round-trips");

		assert_eq!(Each.Digest(), Parsed.Digest(), "digest is stable");

		assert_eq!(64, Each.Digest().len(), "digest is 64 hex chars");
	}

	let Built = Version::New(2, 4, Some(6));

	assert_eq!("2.4.6", Built.Text());

	assert_eq!(Built, Version::Parse("2.4.6").expect("parse"));

	assert_eq!("2.4", Version::New(2, 4, None).Text());
}

use Composite::Vocabulary::Version::Version::VersionVersion as Version;
