//! # Reactor::Port::Bounded: build a bounded typed port and its receiver
//!
//! ## Contract
//!
//! - `bounded(capacity) -> (Port<T>, Receiver<T>)` MUST build a bounded Tokio
//!   mpsc channel of `capacity` clamped to `1..=Semaphore::MAX_PERMITS` and
//!   wrap its sender in a `Port`.
//!
//! ## Limits
//!
//! - The receiver is the raw Tokio receiver; only the sender is wrapped.
//! - A capacity above Tokio's `Semaphore::MAX_PERMITS` is clamped to that
//!   maximum instead of panicking at construction.

use std::sync::{Arc, atomic::AtomicBool};

/// Build a bounded typed port and its matching receiver.
pub fn bounded<T>(
	capacity: usize,
) -> (super::Port<T>, tokio::sync::mpsc::Receiver<T>) {
	let capacity = capacity.clamp(1, tokio::sync::Semaphore::MAX_PERMITS);

	let (sender, receiver) = tokio::sync::mpsc::channel(capacity);

	(super::Port { sender, closed: Arc::new(AtomicBool::new(false)) }, receiver)
}
