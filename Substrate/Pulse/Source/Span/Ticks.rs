//! # Pulse::Span::Ticks: duration in caller ticks
//!
//! ## Contract
//!
//! - `Fn(&Span::PulseSpan) -> u64` MUST report `End - Start`, or zero when the
//!   span is not closed.
//!
//! ## Limits
//!
//! - Saturating subtraction; an inverted span reports zero.

/// Duration in caller ticks, or zero when the span is not closed.
pub fn Fn(Span: &super::PulseSpan) -> u64 {
	Span.Body.End.saturating_sub(Span.Body.Start)
}
