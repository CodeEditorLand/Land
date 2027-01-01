//! # Factory::Test::Library::Report::Manifest_Round_Trips: manifest round-trip
//!
//! ## Contract
//!
//! - A manifest with one expanded record renders, parses and digests back to
//!   itself and refuses a malformed line.

#[test]
fn Fn() {

	let mut Manifest = Factory::Report::Manifest::ReportManifest::New();

	Manifest.Push(Factory::Report::Record::New::Fn(
		Word::Expanded,

		"Texted",

		3,

		"Source/Library.rs:1:1",

		"Target/Out.rs:1:1",

		"Provider",

		"in",

		"out",
	));

	let Text = Manifest.Text();

	let Parsed =
		Factory::Report::Manifest::ReportManifest::Parse(&Text).expect("parse");

	assert_eq!(Parsed, Manifest);

	assert_eq!(Parsed.Text(), Text);

	assert_eq!(Parsed.Digest(), Manifest.Digest());

	assert!(Parsed.Check().is_ok());

	assert!(Factory::Report::Manifest::ReportManifest::Parse("bad\tline").is_err());
}

use Evidential::Record::Word::Enum::RecordWord as Word;
