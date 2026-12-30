//! # Pulse::Test::Round::Ring_Bounds_And_Cleans_Records: ring bounds and cleaning
//!
//! ## Contract
//!
//! - `Ring::New(<Capacity>)` MUST hold at most `<Capacity>` entries, drop the
//!   oldest when full, increment `Dropped_Count()` and keep every entry valid
//!   via `Check()`.
//! - `Ring::Push(<Word>, <Fields>)` MUST clean field whitespace before storing.
//!
//! ## Limits
//!
//! - Fixed capacity only.

#[test]
fn Fn() {

	let mut Each = Ring::New(2);

	Each.Push(Word::Note, &["one\ttwo"]);

	Each.Push(Word::Note, &["two"]);

	Each.Push(Word::Note, &["three"]);

	assert_eq!(Each.Len(), 2);

	assert_eq!(Each.Capacity(), 2);

	assert_eq!(Each.Dropped_Count(), 1);

	assert_eq!(Each.Entries[0].Field, vec!["two".to_string()]);

	assert_eq!(Each.Last().unwrap().Field, vec!["three".to_string()]);

	assert!(Each.Entries.iter().all(|One| One.Check().is_ok()));
}

use Evidential::Record::Word::Enum::Enum as Word;

use Pulse::Capture::Ring::Struct as Ring;
