//! # Reactor::Operation::OperationHandle: the caller's handle to one operation
//!
//! ## Contract
//!
//! - `key()` MUST return the generational `RequestKey` under which the
//!   operation was registered.
//! - `wait()` MUST resolve with the operation's result or `OperationError` and
//!   disarm the handle so the final drop does not signal cancellation.
//! - Dropping an armed handle MUST cancel the shared `Hosted::Time::Scope::Scope`
//!   handle, so the runtime settles the operation as `Cancelled`, removes its
//!   pending slot and releases its permit.
//! - `detach()` MUST disarm the handle and drop the reply receiver without
//!   cancelling, letting the operation finish for the proactor.
//!
//! ## Limits
//!
//! - Not `Clone`; one handle owns the only reply receiver.
//! - A handle is a cancellation guard by default: dropping it cancels the
//!   operation. Use `detach()` for fire-and-forget submissions.

#[path = "OperationHandle/Detach.rs"]
pub mod Detach;

#[path = "OperationHandle/Drop.rs"]
mod Drop_Impl;

#[path = "OperationHandle/Key.rs"]
pub mod Key;

#[path = "OperationHandle/Wait.rs"]
pub mod Wait;

use tokio::sync::oneshot;
use Hosted::Time::Scope::Scope as Cancellation;

use super::OperationError;
use crate::RequestKey;

/// The caller's handle to one submitted operation.
pub struct OperationHandle<T, E> {
	/// Generational key of the operation in the runtime's slab.
	key: RequestKey,

	/// Receives the caller's result.
	receiver: oneshot::Receiver<Result<T, OperationError<E>>>,

	/// Cancellation scope shared with the pending slot and the task.
	cancel: Cancellation,

	/// Whether dropping this handle should signal cancellation.
	armed: bool,
}

impl<T, E> OperationHandle<T, E> {
	/// Build an armed handle for an admitted operation.
	pub(super) fn new(
		key: RequestKey,

		receiver: oneshot::Receiver<Result<T, OperationError<E>>>,

		cancel: Cancellation,
	) -> Self {
		Self { key, receiver, cancel, armed: true }
	}
}

impl<T, E> std::fmt::Debug for OperationHandle<T, E> {
	fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
		formatter
			.debug_struct("OperationHandle")
			.field("key", &self.key)
			.field("armed", &self.armed)
			.finish()
	}
}
