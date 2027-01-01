//! # Pulse::Capture::Null::ImplCapture: drop every record
//!
//! ## Contract
//!
//! - `impl Capture::Trait for Null::CaptureNull` MUST accept and drop every
//!   record.
//!
//! ## Limits
//!
//! - No state is recorded.

impl super::super::Trait::PulseCapture for super::CaptureNull {
	fn Record(&mut self, _Word: Word, _Fields: &[&str]) {}
}

use Evidential::Record::Word::Enum::RecordWord as Word;
