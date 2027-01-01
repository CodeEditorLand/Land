//! # Reactor::Latest::New: build a latest-value cell
//!
//! ## Contract
//!
//! - `new(initial) -> Self` MUST build a cell holding `initial`.
//!
//! ## Limits
//!
//! - The cell stays live even with no receivers.

impl<T: Clone> super::Latest<T> {
	/// Build a cell holding `initial`.
	pub fn new(initial: T) -> Self {
		let (sender, _) = tokio::sync::watch::channel(initial);

		Self { sender }
	}
}
