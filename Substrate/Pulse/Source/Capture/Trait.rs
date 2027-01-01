//! # Pulse::Capture::Trait: a sink for development records
//!
//! ## Contract
//!
//! - `Record(&mut self, <Word>, <Field>)` MUST capture one record.
//!
//! ## Limits
//!
//! - The trait owns no storage; implementers decide what a record becomes.

/// A sink for development records.
pub trait PulseCapture {
	/// Capture one record.
	fn Record(&mut self, Word: Word, Field: &[&str]);
}

use Evidential::Record::Word::Enum::RecordWord as Word;
