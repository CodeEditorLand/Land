//! # Reactor::RequestSlab::Is_Empty: report whether no values are live
//!
//! ## Contract
//!
//! - `is_empty() -> bool` MUST be true exactly when `len() == 0`.
//!
//! ## Limits
//!
//! - A slab with only stale keys is empty.

impl<T> super::RequestSlab<T> {

	/// Report whether the slab has no live values.
	pub fn is_empty(&self) -> bool { self.entries.is_empty() }
}
