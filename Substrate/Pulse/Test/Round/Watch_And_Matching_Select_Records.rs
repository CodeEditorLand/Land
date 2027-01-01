//! # Pulse::Test::Round::Watch_And_Matching_Select_Records: watch matching
//!
//! ## Contract
//!
//! - `Ring::Matching::Fn(&<Watch>)` MUST select entries by `Word` and/or
//!   `Contains` substring.
//!
//! ## Limits
//!
//! - Word and substring watches only.

#[test]
fn Fn() {

	let mut Each = Ring::New::Fn(4);

	Ring::Push::Fn(&mut Each, Word::Done, &["build", "ok"]);

	Ring::Push::Fn(&mut Each, Word::Fail, &["build", "edge"]);

	assert_eq!(
		Ring::Matching::Fn(&Each, &Watch::New(Some(Word::Fail), None)).len(),

		1
	);

	let By_Text = Watch::New(None, Some("edge".to_string()));

	assert_eq!(Ring::Matching::Fn(&Each, &By_Text).len(), 1);

	assert_eq!(Ring::Matching::Fn(&Each, &By_Text)[0].Body.Word, Word::Fail);
}

use Evidential::Record::Word::Enum::RecordWord as Word;

use Pulse::{Capture::Ring, Record::Watch};
