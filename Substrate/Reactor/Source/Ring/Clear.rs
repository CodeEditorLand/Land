//! # Reactor::Ring::Clear: empty the ring
//!
//! ## Contract
//!
//! - `clear()` MUST remove every retained value and leave `len() == 0`.
//!
//! ## Limits
//!
//! - `dropped` is cumulative and is not reset by `clear`.

impl<T> super::Ring<T> {

	/// Remove every retained value.
	pub fn clear(&mut self) { self.entries.clear(); }
}
