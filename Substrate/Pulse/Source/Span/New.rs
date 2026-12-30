//! # Pulse::Span::New: build a span from caller-supplied ticks
//!
//! ## Contract
//!
//! - `New(<Name>, <Start>, <End>) -> Self` MUST build a span from
//!   caller-supplied ticks.
//!
//! ## Limits
//!
//! - The field list starts empty.

impl super::Struct {

	/// Build a span from caller-supplied ticks.
	pub fn New(Name:&str, Start:u64, End:u64) -> Self {
		Self { End, Field:Vec::new(), Name:Name.to_string(), Start }
	}
}
