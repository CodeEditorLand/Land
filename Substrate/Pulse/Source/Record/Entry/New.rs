//! # Pulse::Record::Entry::New: build one entry
//!
//! ## Contract
//!
//! - `New(<Word>, <Field>) -> Self` MUST build one entry from a word and
//!   borrowed fields.
//!
//! ## Limits
//!
//! - Copies each field into an owned `String`.

impl super::Struct {

	/// Build one entry from a word and borrowed fields.
	pub fn New(Word:Word, Field:&[&str]) -> Self {
		Self { Field:Field.iter().map(|Each| Each.to_string()).collect(), Word }
	}
}

use Evidential::Record::Word::Enum::Enum as Word;
