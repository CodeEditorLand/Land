//! # Reactor::Scratch::Is_Empty: report whether the arena has no allocations
//!
//! ## Contract
//!
//! - `is_empty() -> bool` MUST be true exactly when `allocated_bytes() == 0`.
//!
//! ## Limits
//!
//! - A freshly built or reset arena is empty.

impl super::Scratch {

	/// Report whether the arena has no allocations.
	pub fn is_empty(&self) -> bool { self.used == 0 }
}
