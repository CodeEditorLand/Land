//! # Pulse::Span::Live: whether the span has a non-zero duration
//!
//! ## Contract
//!
//! - `Live() -> bool` MUST report a forward span.
//!
//! ## Limits
//!
//! - A zero-length or inverted span is not live.

impl super::Struct {

	/// Whether the span has a non-zero duration.
	pub fn Live(&self) -> bool { self.End > self.Start }
}
