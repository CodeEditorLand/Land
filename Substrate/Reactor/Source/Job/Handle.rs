//! # Reactor::Job::Handle: the cloneable caller handle to one job broker
//!
//! ## Contract
//!
//! - Cloning MUST share the same actor handle, `Latest` view and shutdown
//!   ownership; dropping the last clone MUST send `Command::Shutdown` so the
//!   session supersedes live flights, cancels their operations, releases its
//!   runtime and ends.
//! - `submit(key, job)` MUST box the factory, send `Command::Submit` through
//!   the bounded mailbox and await the shared reply: `Ok(value)` for
//!   `Completed(Ok)`, or the matching `JobError` for every refusal, failure,
//!   cancellation, timeout, supersession, shutdown or closed path.
//! - `cancel(op)` / `cancel_key(key)` / `cancel_all()` MUST send the matching
//!   command and await the session's typed answer; `invalidate()` MUST return
//!   the new generation; `shutdown()` MUST wait until shutdown was processed.
//! - `snapshot()` / `subscribe()` / `is_closed()` MUST read the published
//!   `Latest` view without awaiting.
//!
//! ## Limits
//!
//! - `submit` needs a Tokio runtime context on admission because the session
//!   spawns the operation task; dropping a `submit` future only drops that
//!   caller's reply, never the shared flight.
//! - A closed command port or a dropped reply channel maps to
//!   `JobError::Closed`; control commands return `Err(JobError::Closed)` when
//!   the actor is gone.

use std::{future::Future, sync::Arc};

use tokio::sync::{oneshot, watch};

use super::{
	CancelToken_Impl::CancelToken,
	Command_Impl::{Command, JobFactory, JobFuture},
	JobError_Impl::JobError,
	Snapshot_Impl::Snapshot,
};

use crate::{Actor::ReactorHandle, Latest, RequestKey};

/// Cheap cloneable handle to one running job broker.
pub struct Handle<K, T, E>
where
	K: Send + Sync + 'static,

	T: Send + 'static,

	E: Send + Sync + 'static, {

	/// Shared actor handle and view.
	inner:Arc<HandleInner<K, T, E>>,
}

/// State shared by every clone of one handle.
struct HandleInner<K, T, E>
where
	K: Send + Sync + 'static,

	T: Send + 'static,

	E: Send + Sync + 'static, {

	/// Bounded command mailbox of the session actor.
	actor:ReactorHandle<Command<K, T, E>>,

	/// Latest published snapshot.
	view:Latest<Arc<Snapshot<K, E>>>,
}

impl<K, T, E> Clone for Handle<K, T, E>
where
	K: Send + Sync + 'static,

	T: Send + 'static,

	E: Send + Sync + 'static,

{

	fn clone(&self) -> Self { Self { inner:self.inner.clone() } }
}

impl<K, T, E> std::fmt::Debug for Handle<K, T, E>
where
	K: Send + Sync + 'static,

	T: Send + 'static,

	E: Send + Sync + 'static,

{

	fn fmt(&self, formatter:&mut std::fmt::Formatter<'_>) -> std::fmt::Result {
		formatter
			.debug_struct("Job::Handle")
			.field("closed", &self.is_closed())
			.finish_non_exhaustive()
	}
}

impl<K, T, E> Drop for HandleInner<K, T, E>
where
	K: Send + Sync + 'static,

	T: Send + 'static,

	E: Send + Sync + 'static,

{

	fn drop(&mut self) {
		if self.actor.is_closed() || self.view.borrow().closed {
			return;
		}

		let (reply, _response) = oneshot::channel();

		if Hosted::Execution::Runtime::Available() {
			let actor = self.actor.clone();

			let _ = Hosted::Execution::Spawn::Owned(
				Hosted::Execution::Lane::ExecutionLane::Background,

				async move {
					let _ = actor.send(Command::Shutdown { reply }).await;
				},
			);
		} else {
			let _ = self.actor.try_send(Command::Shutdown { reply });
		}
	}
}

impl<K, T, E> Handle<K, T, E>
where
	K: Send + Sync + 'static,

	T: Send + 'static,

	E: Send + Sync + 'static,

{

	/// Subscribe to every published snapshot (latest value wins).
	pub fn subscribe(&self) -> watch::Receiver<Arc<Snapshot<K, E>>> {
		self.inner.view.subscribe()
	}

	/// Whether the broker refuses new submissions.
	pub fn is_closed(&self) -> bool {
		self.inner.view.borrow().closed || self.inner.actor.is_closed()
	}
}

impl<K, T, E> Handle<K, T, E>
where
	K: Clone + Ord + Send + Sync + 'static,

	T: Clone + Send + 'static,

	E: Clone + Send + Sync + 'static,

{

	/// Build a handle over an actor and its published view.
	pub(super) fn new(
		actor:ReactorHandle<Command<K, T, E>>,

		view:Latest<Arc<Snapshot<K, E>>>,
	) -> Self {
		Self { inner:Arc::new(HandleInner { actor, view }) }
	}

	/// The newest published broker snapshot (lock-free, never awaits).
	pub fn snapshot(&self) -> Snapshot<K, E> {
		(**self.inner.view.borrow()).clone()
	}

	/// Submit a job for `key`, joining the live flight when one exists.
	pub async fn submit<F, Fut>(&self, key:K, job:F) -> Result<T, JobError<E>>
	where
		F: FnOnce(CancelToken) -> Fut + Send + 'static,

		Fut: Future<Output = Result<T, E>> + Send + 'static, {
		let factory:JobFactory<T, E> =
			Box::new(move |token:CancelToken| -> JobFuture<T, E> {
				Box::pin(job(token))
			});

		let (reply, response) = oneshot::channel();

		self.inner
			.actor
			.send(Command::Submit { key, reply, job:factory })
			.await
			.map_err(|_| JobError::Closed)?;

		match response.await {
			Ok(result) => result,

			Err(_) => Err(JobError::Closed),
		}
	}

	/// Cancel one live operation by its generational key.
	pub async fn cancel(&self, op:RequestKey) -> Result<bool, JobError<E>> {
		let (reply, response) = oneshot::channel();

		self.inner
			.actor
			.send(Command::Cancel { op, reply })
			.await
			.map_err(|_| JobError::Closed)?;

		response.await.map_err(|_| JobError::Closed)
	}

	/// Cancel the live flight for a logical key.
	pub async fn cancel_key(&self, key:K) -> Result<bool, JobError<E>> {
		let (reply, response) = oneshot::channel();

		self.inner
			.actor
			.send(Command::CancelKey { key, reply })
			.await
			.map_err(|_| JobError::Closed)?;

		response.await.map_err(|_| JobError::Closed)
	}

	/// Cancel every live operation.
	pub async fn cancel_all(&self) -> Result<usize, JobError<E>> {
		let (reply, response) = oneshot::channel();

		self.inner
			.actor
			.send(Command::CancelAll { reply })
			.await
			.map_err(|_| JobError::Closed)?;

		response.await.map_err(|_| JobError::Closed)
	}

	/// Bump the generation and supersede every live flight.
	pub async fn invalidate(&self) -> Result<u64, JobError<E>> {
		let (reply, response) = oneshot::channel();

		self.inner
			.actor
			.send(Command::Invalidate { reply })
			.await
			.map_err(|_| JobError::Closed)?;

		response.await.map_err(|_| JobError::Closed)?
	}

	/// Request graceful shutdown and wait until the session processed it.
	pub async fn shutdown(&self) -> Result<(), JobError<E>> {
		let (reply, response) = oneshot::channel();

		self.inner
			.actor
			.send(Command::Shutdown { reply })
			.await
			.map_err(|_| JobError::Closed)?;

		response.await.map_err(|_| JobError::Closed)
	}
}
