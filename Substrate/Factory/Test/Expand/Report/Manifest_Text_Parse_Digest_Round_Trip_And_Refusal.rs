//! # Factory::Test::Expand::Report::Manifest_Text_Parse_Digest_Round_Trip_And_Refusal: manifest round-trip
//!
//! ## Contract
//!
//! - A manifest renders one record per line, parses back, ignores blank lines,
//!   refuses a malformed middle line and digests differently when changed.

#[test]
fn Fn() {

	let Empty_Manifest = Report::Manifest::ReportManifest::New();

	assert_eq!(Empty_Manifest.Len(), 0);

	assert!(Empty_Manifest.Is_Empty());

	assert_eq!(Empty_Manifest.Text(), "");

	assert_eq!(Empty_Manifest.Digest(), Report::DigestOf::Fn(""));

	assert!(Empty_Manifest.Check().is_ok());

	let mut Manifest = Report::Manifest::ReportManifest::New();

	Manifest.Push(Report::Record::New::Fn(
		Word::Expanded,

		"Texted",

		3,

		"Source/Library.rs:1:1",

		"Target/Out.rs:1:1",

		"Provider",

		"in",

		"out",
	));

	Manifest.Push(Report::Record::New::Fn(
		Word::Shape,

		"Or",

		0,

		"Source/Library.rs:9:5",

		"",

		"authored",

		"digest-in",

		"digest-out",
	));

	assert_eq!(Manifest.Len(), 2);

	assert!(!Manifest.Is_Empty());

	Manifest.Check().expect("manifest checks");

	let Text = Manifest.Text();

	assert!(Text.ends_with('\n'), "{Text:?}");

	assert_eq!(Text.lines().count(), 2, "{Text}");

	let Parsed =
		Report::Manifest::ReportManifest::Parse(&Text).expect("manifest parses");

	assert_eq!(Parsed, Manifest);

	assert_eq!(Parsed.Text(), Text);

	assert_eq!(Parsed.Digest(), Report::DigestOf::Fn(&Text));

	assert_eq!(Parsed.Digest(), Manifest.Digest());

	// Blank lines are ignored; the parsed manifest is unchanged.
	let Padded = format!("\n{Text}\n\n");

	assert_eq!(
		Report::Manifest::ReportManifest::Parse(&Padded).expect("blank lines"),

		Manifest
	);

	// Malformed line in the middle refuses and names the line.
	let Broken = format!("{Text}not\ta\trecord\n");

	let Why = Report::Manifest::ReportManifest::Parse(&Broken)
		.expect_err("malformed line must refuse");

	assert!(Why.contains("malformed expansion record"), "{Why}");

	assert!(Why.contains("not\ta\trecord"), "{Why}");

	assert!(Report::Manifest::ReportManifest::Parse("bad\tline").is_err());

	// A different manifest renders a different digest.
	let mut Other = Report::Manifest::ReportManifest::New();

	Other.Push(Report::Record::New::Fn(
		Word::Expanded,

		"Texted",

		3,

		"Source/Library.rs:1:1",

		"Target/Out.rs:1:1",

		"Provider",

		"in",

		"changed",
	));

	assert_ne!(Other.Digest(), Manifest.Digest());
}

use Evidential::Record::Word::Enum::RecordWord as Word;

use Factory::Report;
