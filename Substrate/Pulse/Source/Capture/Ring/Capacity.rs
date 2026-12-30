//! # Pulse::Capture::Ring::Capacity: the ring's fixed capacity
//!
//! ## Contract
//!
//! - `Capacity() -> usize` MUST return the ring's fixed capacity.
//!
//! ## Limits
//!
//! - The capacity never changes after construction.

impl super::Struct {

	/// The ring's fixed capacity.
	pub fn Capacity(&self) -> usize { self.Capacity }
}
