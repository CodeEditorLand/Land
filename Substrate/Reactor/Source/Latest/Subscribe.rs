//! # Reactor::Latest::Subscribe: observe the newest value
//!
//! ## Contract
//!
//! - `subscribe() -> watch::Receiver<T>` MUST return a receiver that sees the
//!   current value and every later newest value.
//!
//! ## Limits
//!
//! - The receiver does not replay values published before `subscribe`.

impl<T:Clone> super::Latest<T> {

	/// Return a receiver that observes the newest published value.
	pub fn subscribe(&self) -> tokio::sync::watch::Receiver<T> {
		self.sender.subscribe()
	}
}
