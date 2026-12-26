//! # Reactor::Port::Bounded: build a bounded typed port and its receiver
//!
//! ## Contract
//!
//! - `bounded(capacity) -> (Port<T>, Receiver<T>)` MUST build a bounded Tokio
//!   mpsc channel of `capacity` (at least one) and wrap its sender in a `Port`.
//!
//! ## Limits
//!
//! - The receiver is the raw Tokio receiver; only the sender is wrapped.

use std::sync::{Arc, atomic::AtomicBool};

/// Build a bounded typed port and its matching receiver.
pub fn bounded<T>(
	capacity:usize,
) -> (super::Port<T>, tokio::sync::mpsc::Receiver<T>) {

	let (sender, receiver) = tokio::sync::mpsc::channel(capacity.max(1));

	(super::Port { sender, closed:Arc::new(AtomicBool::new(false)) }, receiver)
}
