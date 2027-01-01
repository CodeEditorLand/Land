//! # Pulse::Capture::Ring::ImplCapture: ring as a capture sink
//!
//! ## Contract
//!
//! - `impl Capture::Trait for Ring::CaptureRing` MUST write through to the
//!   ring.
//!
//! ## Limits
//!
//! - Delegates to `Ring::Push::Fn`.

impl super::super::Trait::PulseCapture for super::CaptureRing {
	fn Record(&mut self, Word: Word, Field: &[&str]) {
		super::Push::Fn(self, Word, Field);
	}
}

use Evidential::Record::Word::Enum::RecordWord as Word;
