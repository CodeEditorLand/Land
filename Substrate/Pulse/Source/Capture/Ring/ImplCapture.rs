//! # Pulse::Capture::Ring::ImplCapture: ring as a capture sink
//!
//! ## Contract
//!
//! - `impl Capture::Trait for Ring::Struct` MUST write through to the ring.
//!
//! ## Limits
//!
//! - Delegates to `Ring::Struct::Push`.

impl super::super::Trait::Trait for super::Struct {

	fn Record(&mut self, Word:Word, Field:&[&str]) { self.Push(Word, Field); }
}

use Evidential::Record::Word::Enum::Enum as Word;
