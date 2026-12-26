//! # Reactor::Operation::Spawn_Operations: spawn a proactor wired to a runtime
//!
//! ## Contract
//!
//! - `spawn_operations(proactor, capacity, max_in_flight, sink)` MUST spawn
//!   `proactor` through `Actor::spawn_proactor` with the bounded completion
//!   mailbox of `capacity` (at least one), build an `Operations` handle bound
//!   to that proactor's port and to `max_in_flight` (at least one), and return
//!   both the handle and the proactor task's `JoinHandle`.
//! - The proactor's `Completion` type MUST be `Completion<T, E>`.
//!
//! ## Limits
//!
//! - Must be called inside a Tokio runtime context; panics otherwise.
//! - The proactor task ends when every handle to its port is dropped and the
//!   mailbox is drained; the `Operations` handle holds one port clone, so drop
//!   it to let the proactor finish.

use super::{Completion, Operations};

use crate::Actor::{Proactor, spawn_proactor};

/// Spawn a proactor and return the operation runtime wired to its mailbox.
pub fn spawn_operations<T, E, P, S>(
	proactor:P,

	capacity:usize,

	max_in_flight:usize,

	sink:S,
) -> (Operations<T, E>, tokio::task::JoinHandle<()>)

where
	T: Clone + Send + 'static,

	E: Clone + Send + 'static,

	P: Proactor<Completion = Completion<T, E>>,

	S: FnMut(P::Event) + Send + 'static, {

	let (handle, task) = spawn_proactor(proactor, capacity, sink);

	let operations = Operations::new(handle, max_in_flight);

	(operations, task)
}
