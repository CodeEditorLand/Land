//! # Factory::Test::Expand::Report::Report_Record_Folds_Tabs_And_Newlines_To_One_Line: folding
//!
//! ## Contract
//!
//! - Tabs and newlines in record fields fold to single spaces so the rendered
//!   record is one line and parses back.

#[test]
fn Fn() {

	let Dirty = Report::Record::Struct::New(
		Word::Expanded,

		"Shape\tName",

		0,

		"Here\nPath",

		"There\tSite",

		"Origin",

		"in",

		"out",
	);

	let Text = Dirty.Text();

	assert_eq!(Text.lines().count(), 1, "{Text}");

	let Parsed =
		Report::Record::Struct::Parse(&Text).expect("folded line parses");

	assert_eq!(Parsed.Shape, "Shape Name");

	assert_eq!(Parsed.Here, "Here Path");

	assert_eq!(Parsed.There, "There Site");

	assert_eq!(Parsed.Word, Word::Expanded);
}

use Evidential::Record::Word::Enum::Enum as Word;

use Factory::Report;
