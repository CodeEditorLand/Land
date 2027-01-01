//! # Reactor::Ring::Len: count retained values
//!
//! ## Contract
//!
//! - `len() -> usize` MUST return the number of retained values.
//!
//! ## Limits
//!
//! - Never exceeds `capacity()`.

impl<T> super::Ring<T> {

	/// Return the number of retained values.
	pub fn len(&self) -> usize { self.entries.len() }
}
