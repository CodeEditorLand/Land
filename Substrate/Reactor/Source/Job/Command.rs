//! # Reactor::Job::Command: typed commands and type-erased job factories
//!
//! ## Contract
//!
//! - `Command` MUST be the single concrete command type of the session actor,
//!   so every `Handle` submission is boxed into one `JobFactory` before it
//!   enters the bounded command mailbox.
//! - `JobFuture` MUST be a `Send + 'static` boxed future returning the job's
//!   `Result<T, E>`; `JobFactory` MUST be a one-shot closure receiving the
//!   cooperative `CancelToken`.
//! - `ActorSlot` MUST hold the session's own actor handle so the forwarding
//!   proactor can route completions into the bounded command mailbox;
//!   `lock_slot` MUST recover a poisoned mutex.
//!
//! ## Limits
//!
//! - Type erasure boxes each admitted job once; the factory is invoked only
//!   after a permit was acquired and the future is moved into the operation
//!   runtime. A refused submission drops the boxed factory without calling it.

use std::{
	future::Future,
	pin::Pin,
	sync::{Arc, Mutex},
};

use tokio::sync::oneshot;

use super::{CancelToken_Impl::CancelToken, JobError_Impl::JobError};
use crate::{Actor::ReactorHandle, Completion, RequestKey};

/// Type-erased future produced by an admitted job factory.
pub(super) type JobFuture<T, E> =
	Pin<Box<dyn Future<Output = Result<T, E>> + Send + 'static>>;

/// Type-erased job factory receiving the cooperative cancellation token.
pub(super) type JobFactory<T, E> =
	Box<dyn FnOnce(CancelToken) -> JobFuture<T, E> + Send + 'static>;

/// Shared slot holding the session's own actor handle for completion
/// forwarding.
pub(super) type ActorSlot<K, T, E> =
	Arc<Mutex<Option<ReactorHandle<Command<K, T, E>>>>>;

/// Borrow the actor slot, recovering a poisoned mutex.
pub(super) fn lock_slot<K, T, E>(
	slot: &Mutex<Option<ReactorHandle<Command<K, T, E>>>>,
) -> std::sync::MutexGuard<'_, Option<ReactorHandle<Command<K, T, E>>>> {
	slot.lock().unwrap_or_else(|each| each.into_inner())
}

/// Typed commands accepted by the job session actor.
pub(super) enum Command<K, T, E> {
	/// Admit a new flight or coalesce onto the live flight for `key`.
	Submit {
		key: K,

		reply: oneshot::Sender<Result<T, JobError<E>>>,

		job: JobFactory<T, E>,
	},

	/// Cancel one live operation by its generational key.
	Cancel { op: RequestKey, reply: oneshot::Sender<bool> },

	/// Cancel the live flight for a logical key.
	CancelKey { key: K, reply: oneshot::Sender<bool> },

	/// Cancel every live operation.
	CancelAll { reply: oneshot::Sender<usize> },

	/// Bump the generation and supersede every live flight.
	Invalidate { reply: oneshot::Sender<Result<u64, JobError<E>>> },

	/// Internal completion routed from the forwarding proactor.
	Completed(Completion<T, E>),

	/// Graceful shutdown.
	Shutdown { reply: oneshot::Sender<()> },
}
