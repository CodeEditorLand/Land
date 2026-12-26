//! # Pulse::Span::Ticks: duration in caller ticks
//!
//! ## Contract
//!
//! - `Ticks() -> u64` MUST report `End - Start`, or zero when the span is not
//!   closed.
//!
//! ## Limits
//!
//! - Saturating subtraction; an inverted span reports zero.

impl super::Struct {

	/// Duration in caller ticks, or zero when the span is not closed.
	pub fn Ticks(&self) -> u64 { self.End.saturating_sub(self.Start) }
}
