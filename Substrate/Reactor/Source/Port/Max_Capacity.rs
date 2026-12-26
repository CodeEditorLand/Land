//! # Reactor::Port::Max_Capacity: report the fixed buffer bound
//!
//! ## Contract
//!
//! - `max_capacity() -> usize` MUST return the fixed buffer capacity chosen
//!   when the port was built (at least one).
//!
//! ## Limits
//!
//! - The bound never changes.

impl<T> super::Port<T> {

	/// Return the fixed buffer capacity.
	pub fn max_capacity(&self) -> usize { self.sender.max_capacity() }
}
