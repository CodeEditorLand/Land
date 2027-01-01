//! # Factory::Test::Expand::Report::Report_Record_Folds_Tabs_And_Newlines_To_One_Line: folding
//!
//! ## Contract
//!
//! - Tabs and newlines in record fields fold to single spaces so the rendered
//!   record is one line and parses back.

#[test]
fn Fn() {

	let Dirty = Report::Record::New::Fn(
		Word::Expanded,

		"Shape\tName",

		0,

		"Here\nPath",

		"There\tSite",

		"Origin",

		"in",

		"out",
	);

	let Text = Report::Record::Text::Fn(&Dirty);

	assert_eq!(Text.lines().count(), 1, "{Text}");

	let Parsed =
		Report::Record::Parse::Fn(&Text).expect("folded line parses");

	assert_eq!(Report::Record::Shape(&Parsed), "Shape Name");

	assert_eq!(Report::Record::Here(&Parsed), "Here Path");

	assert_eq!(Report::Record::There(&Parsed), "There Site");

	assert_eq!(Parsed.Body.Word, Word::Expanded);
}

use Evidential::Record::Word::Enum::RecordWord as Word;

use Factory::Report;
