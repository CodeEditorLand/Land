//! # Reactor::Latest::Borrow: read the current value
//!
//! ## Contract
//!
//! - `borrow() -> watch::Ref<'_, T>` MUST return a reference guard to the
//!   current value.
//!
//! ## Limits
//!
//! - The guard holds a read lock on the watch value; drop it before awaiting.

impl<T:Clone> super::Latest<T> {

	/// Borrow the current value.
	pub fn borrow(&self) -> tokio::sync::watch::Ref<'_, T> {
		self.sender.borrow()
	}
}
