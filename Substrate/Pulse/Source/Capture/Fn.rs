//! # Pulse::Capture::Fn: capture one record into the process-wide ring
//!
//! ## Contract
//!
//! - `Fn(<Word>, <Field>)` MUST push one cleaned entry into the process-wide
//!   development ring.
//!
//! ## Limits
//!
//! - A poisoned lock is ignored; the record is dropped.

/// Capture one record into the process-wide development ring.
pub fn Fn(Word: Word, Field: &[&str]) {
	if let Ok(mut Each) = crate::Plane::Fn::Fn().lock() {
		crate::Capture::Ring::Push::Fn(&mut Each, Word, Field);
	}
}

use Evidential::Record::Word::Enum::RecordWord as Word;
