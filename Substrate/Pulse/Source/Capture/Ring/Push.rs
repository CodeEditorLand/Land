//! # Pulse::Capture::Ring::Push: push one record, dropping the oldest when full
//!
//! ## Contract
//!
//! - `Fn(&mut Ring::CaptureRing, <Word>, <Field>)` MUST clean field whitespace before
//!   storing, drop the oldest entry when full and increment `Dropped`.
//!
//! ## Limits
//!
//! - An entry that still fails its check is dropped.

/// Push one record, dropping the oldest when full.
/// Fields are cleaned of tabs and newlines before the entry is built; an
/// entry that still fails its check is dropped.
pub fn Fn(Ring:&mut super::CaptureRing, Word:Word, Field:&[&str]) {

	let Cleaned:Vec<String> = Field
		.iter()
		.map(|Each| Evidential::Field::Clean::Fn(Each))
		.collect();

	let Borrowed:Vec<&str> = Cleaned.iter().map(String::as_str).collect();

	let Entry = Evidential::Record::Row::New(Word, &Borrowed);

	if Evidential::Record::Row::Validate_Record(&Entry.Body).is_err() {
		return;
	}

	if Ring.Body.Entries.len() >= Ring.Body.Capacity {
		Ring.Body.Entries.pop_front();

		Ring.Body.Dropped += 1;
	}

	Ring.Body.Entries.push_back(Entry);
}

use Evidential::Record::Word::Enum::RecordWord as Word;
