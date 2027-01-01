//! # Pulse::Test::Round::Ring_Bounds_And_Cleans_Records: ring bounds and cleaning
//!
//! ## Contract
//!
//! - `Ring::New::Fn(<Capacity>)` MUST hold at most `<Capacity>` entries, drop
//!   the oldest when full, increment `Dropped_Count::Fn` and keep every entry
//!   valid via `Evidential::Record::Row::Validate_Record`.
//! - `Ring::Push::Fn(<Word>, <Fields>)` MUST clean field whitespace before
//!   storing.
//!
//! ## Limits
//!
//! - Fixed capacity only.

#[test]
fn Fn() {
	let mut Each = Ring::New::Fn(2);

	Ring::Push::Fn(&mut Each, Word::Note, &["one\ttwo"]);

	Ring::Push::Fn(&mut Each, Word::Note, &["two"]);

	Ring::Push::Fn(&mut Each, Word::Note, &["three"]);

	assert_eq!(Ring::Len::Fn(&Each), 2);

	assert_eq!(Ring::Capacity::Fn(&Each), 2);

	assert_eq!(Ring::Dropped_Count::Fn(&Each), 1);

	assert_eq!(Each.Body.Entries[0].Body.Fields, vec!["two".to_string()]);

	assert_eq!(
		Ring::Last::Fn(&Each).unwrap().Body.Fields,
		vec!["three".to_string()]
	);

	assert!(Each.Body.Entries.iter().all(|One| {
		Evidential::Record::Row::Validate_Record(&One.Body).is_ok()
	}));
}

use Evidential::Record::Word::Enum::RecordWord as Word;
use Pulse::Capture::Ring;
