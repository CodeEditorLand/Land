//! # Pulse::Span::Overlaps: whether two spans overlap in time
//!
//! ## Contract
//!
//! - `Overlaps(&Span::Struct) -> bool` MUST report intersecting spans.
//!
//! ## Limits
//!
//! - Touching endpoints do not overlap.

impl super::Struct {

	/// Whether two spans overlap in time.
	pub fn Overlaps(&self, Other:&super::Struct) -> bool {
		self.Start < Other.End && Other.Start < self.End
	}
}
