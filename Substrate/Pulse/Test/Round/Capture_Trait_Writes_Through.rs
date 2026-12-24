//! # Pulse::Test::Round::Capture_Trait_Writes_Through: sink write-through
//!
//! ## Contract
//!
//! - `Capture::Trait::Record` MUST write through to a ring;
//!   `Capture::Null::Struct::Record` MUST drop the record;
//!   `Capture::Ring::Struct::Drain()` MUST empty the ring and return its
//!   entries.
//!
//! ## Limits
//!
//! - Fixed capacity only.

#[test]
fn Fn() {
	let mut Each = Ring::New(4);

	Capture::Record(&mut Each, Word::Note, &["one"]);

	assert_eq!(Each.Len(), 1);

	Null.Record(Word::Note, &["dropped"]);

	assert_eq!(Each.Drain().len(), 1);

	assert!(Each.Is_Empty());
}

use Evidential::Record::Word::Enum::Enum as Word;

use Pulse::Capture::Null::Struct as Null;

use Pulse::Capture::Ring::Struct as Ring;

use Pulse::Capture::Trait::Trait as Capture;
