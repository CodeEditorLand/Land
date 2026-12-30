//! # Pulse::Capture::Ring::Len: number of retained entries
//!
//! ## Contract
//!
//! - `Len() -> usize` MUST return the number of retained entries.
//!
//! ## Limits
//!
//! - Counts retained entries only.

impl super::Struct {

	/// Number of retained entries.
	pub fn Len(&self) -> usize { self.Entries.len() }
}
