//! # Pulse::Capture::Ring::Dropped_Count: entries dropped on overflow
//!
//! ## Contract
//!
//! - `Dropped_Count() -> usize` MUST return the number of entries dropped
//!   because the ring was full.
//!
//! ## Limits
//!
//! - Counts drops only; draining does not reset it.

impl super::Struct {

	/// Number of entries dropped because the ring was full.
	pub fn Dropped_Count(&self) -> usize { self.Dropped }
}
