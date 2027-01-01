//! # Reactor::RequestSlab::Get_Mut: mutably borrow a value by key
//!
//! ## Contract
//!
//! - `get_mut(key) -> Option<&mut T>` MUST return the live value, or `None`
//!   when `key` is stale.
//!
//! ## Limits
//!
//! - Borrows the slab mutably for the lifetime of the returned reference.

impl<T> super::RequestSlab<T> {

	/// Mutably borrow the value addressed by `key`.
	pub fn get_mut(&mut self, key:super::RequestKey) -> Option<&mut T> {
		self.entries.get_mut(key)
	}
}
