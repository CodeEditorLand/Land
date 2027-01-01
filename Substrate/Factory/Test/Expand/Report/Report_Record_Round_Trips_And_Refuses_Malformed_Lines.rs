//! # Factory::Test::Expand::Report::Report_Record_Round_Trips_And_Refuses_Malformed_Lines: record round-trip
//!
//! ## Contract
//!
//! - A complete record renders eight tab-separated fields, parses back to the
//!   same record and refuses malformed lines and incomplete records.

#[test]
fn Fn() {

	let One = Report::Record::New::Fn(
		Word::Expanded,

		"Texted",

		3,

		"Source/Library.rs:1:1",

		"Out/Library.rs:1:1",

		"Provider",

		"in",

		"out",
	);

	Report::Record::Check::Fn(&One).expect("complete record checks");

	let Text = Report::Record::Text::Fn(&One);

	let Parts:Vec<&str> = Text.split('\t').collect();

	assert_eq!(Parts.len(), 8, "{Text}");

	assert_eq!(Parts[0], "expanded");

	assert_eq!(Parts[1], "Texted");

	assert_eq!(Parts[2], "3");

	assert_eq!(Parts[3], "Source/Library.rs:1:1");

	assert_eq!(Parts[4], "Out/Library.rs:1:1");

	assert_eq!(Parts[5], "Provider");

	assert_eq!(Parts[6], "in");

	assert_eq!(Parts[7], "out");

	assert_eq!(Report::Record::Parse::Fn(&Text), Some(One.clone()));

	assert_eq!(Report::Record::Text::Fn(&One), Text);

	// Wrong field count.
	assert_eq!(Report::Record::Parse::Fn(""), None);

	assert_eq!(
		Report::Record::Parse::Fn(
			"expanded\tTexted\t3\there\tthere\torigin\tin"
		),

		None
	);

	assert_eq!(
		Report::Record::Parse::Fn(
			"expanded\tTexted\t3\there\tthere\torigin\tin\tout\textra"
		),

		None
	);

	// Unknown word and non-numeric or overflowing ID.
	assert_eq!(
		Report::Record::Parse::Fn(
			"bogus\tTexted\t3\there\tthere\torigin\tin\tout"
		),

		None
	);

	assert_eq!(
		Report::Record::Parse::Fn(
			"expanded\tTexted\tx\there\tthere\torigin\tin\tout"
		),

		None
	);

	assert_eq!(
		Report::Record::Parse::Fn(
			"expanded\tTexted\t70000\there\tthere\torigin\tin\tout"
		),

		None
	);

	// A record that fails `Check` is not parsed back.
	assert_eq!(
		Report::Record::Parse::Fn(
			"expanded\t\t3\there\tthere\torigin\tin\tout"
		),

		None
	);

	assert_eq!(
		Report::Record::Parse::Fn(
			"expanded\tTexted\t3\t\tthere\torigin\tin\tout"
		),

		None
	);

	let No_Shape = Report::Record::New::Fn(
		Word::Expanded,

		"",

		0,

		"Here.rs:1:1",

		"",

		"",

		"in",

		"out",
	);

	let Why = Report::Record::Check::Fn(&No_Shape).expect_err("empty shape must refuse");

	assert!(Why.contains("no shape name"), "{Why}");

	let No_Here = Report::Record::New::Fn(
		Word::Expanded,

		"Shape",

		0,

		"",

		"",

		"",

		"in",

		"out",
	);

	let Why = Report::Record::Check::Fn(&No_Here).expect_err("empty call site must refuse");

	assert!(Why.contains("no call-site path"), "{Why}");

	assert!(Why.contains("Shape"), "{Why}");
}

use Evidential::Record::Word::Enum::RecordWord as Word;

use Factory::Report;
