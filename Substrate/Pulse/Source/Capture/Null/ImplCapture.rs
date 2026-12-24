//! # Pulse::Capture::Null::ImplCapture: drop every record
//!
//! ## Contract
//!
//! - `impl Capture::Trait for Null::Struct` MUST accept and drop every record.
//!
//! ## Limits
//!
//! - No state is recorded.

use Evidential::Record::Word::Enum::Enum as Word;

impl super::super::Trait::Trait for super::Struct {
	fn Record(&mut self, _Word:Word, _Fields:&[&str]) {}
}
