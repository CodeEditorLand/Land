//! # Pulse::Test::Round::Capture_Trait_Writes_Through: sink write-through
//!
//! ## Contract
//!
//! - `Capture::Trait::Record` MUST write through to a ring;
//!   `Capture::Null::CaptureNull::Record` MUST drop the record;
//!   `Ring::Drain::Fn` MUST empty the ring and return its entries.
//!
//! ## Limits
//!
//! - Fixed capacity only.

#[test]
fn Fn() {

	let mut Each = Ring::New::Fn(4);

	Capture::Record(&mut Each, Word::Note, &["one"]);

	assert_eq!(Ring::Len::Fn(&Each), 1);

	Null.Record(Word::Note, &["dropped"]);

	assert_eq!(Ring::Drain::Fn(&mut Each).len(), 1);

	assert!(Ring::Is_Empty::Fn(&Each));
}

use Evidential::Record::Word::Enum::RecordWord as Word;

use Pulse::Capture::{
	Null::CaptureNull as Null,
	Ring,
	Trait::PulseCapture as Capture,
};
