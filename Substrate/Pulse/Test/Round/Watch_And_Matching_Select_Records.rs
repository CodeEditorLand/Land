//! # Pulse::Test::Round::Watch_And_Matching_Select_Records: watch matching
//!
//! ## Contract
//!
//! - `Ring::Matching(&<Watch>)` MUST select entries by `Word` and/or `Contains`
//!   substring.
//!
//! ## Limits
//!
//! - Word and substring watches only.

#[test]
fn Fn() {
	let mut Each = Ring::New(4);

	Each.Push(Word::Done, &["build", "ok"]);

	Each.Push(Word::Fail, &["build", "edge"]);

	assert_eq!(
		Each.Matching(&Watch { Contains:None, Word:Some(Word::Fail) }).len(),
		1
	);

	let ByText = Watch { Contains:Some("edge".to_string()), Word:None };

	assert_eq!(Each.Matching(&ByText).len(), 1);

	assert_eq!(Each.Matching(&ByText)[0].Word, Word::Fail);
}

use Evidential::Record::Word::Enum::Enum as Word;

use Pulse::Capture::Ring::Struct as Ring;

use Pulse::Record::Watch::Struct as Watch;
