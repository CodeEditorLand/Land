//! # Pulse::Span::Overlaps: whether two spans overlap in time
//!
//! ## Contract
//!
//! - `Fn(&Span::PulseSpan, &Span::PulseSpan) -> bool` MUST report intersecting
//!   spans.
//!
//! ## Limits
//!
//! - Touching endpoints do not overlap.

/// Whether two spans overlap in time.
pub fn Fn(One: &super::PulseSpan, Other: &super::PulseSpan) -> bool {
	One.Body.Start < Other.Body.End && Other.Body.Start < One.Body.End
}
