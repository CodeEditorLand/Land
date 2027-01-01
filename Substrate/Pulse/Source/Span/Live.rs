//! # Pulse::Span::Live: whether the span has a non-zero duration
//!
//! ## Contract
//!
//! - `Fn(&Span::PulseSpan) -> bool` MUST report a forward span.
//!
//! ## Limits
//!
//! - A zero-length or inverted span is not live.

/// Whether the span has a non-zero duration.
pub fn Fn(Span: &super::PulseSpan) -> bool { Span.Body.End > Span.Body.Start }
