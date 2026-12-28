//! # Reactor::Ring::Is_Empty: report whether the ring retains nothing
//!
//! ## Contract
//!
//! - `is_empty() -> bool` MUST be true exactly when `len() == 0`.
//!
//! ## Limits
//!
//! - A zero-capacity ring is always empty.

impl<T> super::Ring<T> {

	/// Report whether the ring retains no values.
	pub fn is_empty(&self) -> bool { self.entries.is_empty() }
}
