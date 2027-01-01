//! # Reactor::Latest: a coalescing latest-value cell
//!
//! ## Contract
//!
//! - `Latest::new(initial)` MUST start with `initial`.
//! - `publish(value)` MUST replace the current value without error when no
//!   receivers exist, and MUST coalesce intermediate publishes for a slow
//!   receiver.
//! - `subscribe()` MUST return a Tokio watch receiver that observes the newest
//!   published value.
//! - `borrow()` MUST return a watch reference to the current value.
//!
//! ## Limits
//!
//! - In-process only; receivers observe only the newest value, never the
//!   history between reads.

#[path = "Latest/Borrow.rs"]
pub mod Borrow;

#[path = "Latest/New.rs"]
pub mod New;

#[path = "Latest/Publish.rs"]
pub mod Publish;

#[path = "Latest/Subscribe.rs"]
pub mod Subscribe;

/// A cloneable latest-value cell that coalesces intermediate values.
pub struct Latest<T> {

	/// The underlying watch sender.
	sender: tokio::sync::watch::Sender<T>,
}

impl<T> Clone for Latest<T> {

	fn clone(&self) -> Self { Self { sender: self.sender.clone() } }
}

impl<T> std::fmt::Debug for Latest<T> {

	fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
		formatter.debug_struct("Latest").finish_non_exhaustive()
	}
}
