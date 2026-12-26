//! # Reactor::RequestSlab::Clear: remove every value and invalidate every key
//!
//! ## Contract
//!
//! - `clear()` MUST remove every live value and make every outstanding key
//!   stale.
//!
//! ## Limits
//!
//! - Keys issued before `clear` never become live again.

impl<T> super::RequestSlab<T> {

	/// Remove every value and invalidate every outstanding key.
	pub fn clear(&mut self) { self.entries.clear(); }
}
