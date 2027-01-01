//! # Reactor::Supervisor: structured child-task supervision over a Tokio JoinSet
//!
//! ## Contract
//!
//! - `Supervisor::new()` MUST build an empty supervisor that owns no tasks.
//! - `spawn(future)` MUST spawn one child on the current Tokio runtime, assign
//!   it a supervisor-local `ChildID`, and return that id.
//! - `spawn_restartable(factory, policy)` MUST spawn a child whose factory is
//!   invoked again when the child task panics, up to `policy.max_restarts()`
//!   restarts; a normal return, an abort and a cancelled task MUST NEVER be
//!   restarted.
//! - `join_next()` MUST await the next terminal child exit after applying
//!   restarts, returning `Completed(value)`, `Panicked` or `Cancelled` with the
//!   child id and the number of restarts spent on that child.
//! - `try_join_next()` MUST be the non-blocking form and `wait_all()` MUST
//!   drain every child to a terminal exit.
//! - `abort(child)` MUST request cancellation of the addressed live child and
//!   report whether it was tracked; `abort_all()` MUST request cancellation of
//!   every child.
//! - `shutdown(timeout)` MUST abort every child and wait until every child has
//!   been joined or the timeout elapses, returning whether all terminated;
//!   during shutdown no child is restarted.
//! - `spawn_reactor` / `spawn_proactor` on `Supervisor<()>` MUST spawn an
//!   `Actor::Reactor` or `Actor::Proactor` runner as a supervised child and
//!   return its typed handle together with the child id.
//! - Dropping a supervisor MUST abort every child task still in its set (Tokio
//!   `JoinSet` drop semantics).
//!
//! ## Limits
//!
//! - In-process Tokio tasks only. Restart is triggered by panics only; a child
//!   that returns a value (even `Result::Err`) is `Completed`, and an aborted
//!   or otherwise cancelled child is `Cancelled` and never restarted.
//! - Panic payloads are dropped; a `Panicked` exit carries no error value.
//!   Catching panics requires unwinding, so under `panic = "abort"` builds a
//!   panicking child aborts the process instead of producing a `JoinError`.
//! - `spawn*`, `join_next`, `try_join_next` (on a ready set), `wait_all` and
//!   `shutdown` require a Tokio runtime context where noted; `spawn*` panic
//!   outside a runtime exactly like `Actor::spawn`.
//! - `shutdown` returns `false` when any child has not terminated before the
//!   timeout; remaining children stay tracked and are aborted again on drop. A
//!   zero timeout only succeeds when the set is already empty (or all children
//!   were joined before the call).
//! - `len` counts tasks not yet joined, including finished-but-unjoined tasks;
//!   `restarts` is a cumulative saturating counter.
//! - Child ids are local to one supervisor and never reused until `u64`
//!   saturation; they are not globally unique across supervisors.
//! - The factory's first invocation runs synchronously in `spawn_restartable`,
//!   so a panic there propagates to the caller. A factory panic during a
//!   restart is reported as `ChildOutcome::Panicked` with no further retry.
//! - The supervisor keeps one map entry per live child and one per live task;
//!   memory is bounded by the number of children it owns, not by history.

#[path = "Supervisor/Abort.rs"]
pub mod Abort;

#[path = "Supervisor/Actors.rs"]
pub mod Actors;

#[path = "Supervisor/ChildExit.rs"]
mod ChildExit_Impl;

pub use ChildExit_Impl::ChildExit;

#[path = "Supervisor/ChildID.rs"]
mod ChildID_Impl;

pub use ChildID_Impl::ChildID;

#[path = "Supervisor/ChildOutcome.rs"]
mod ChildOutcome_Impl;

pub use ChildOutcome_Impl::ChildOutcome;

#[path = "Supervisor/Join_Next.rs"]
pub mod Join_Next;

#[path = "Supervisor/New.rs"]
pub mod New;

#[path = "Supervisor/RestartPolicy.rs"]
mod RestartPolicy_Impl;

pub use RestartPolicy_Impl::RestartPolicy;

#[path = "Supervisor/Shutdown.rs"]
pub mod Shutdown;

#[path = "Supervisor/Spawn.rs"]
pub mod Spawn;

#[path = "Supervisor/Spawn_Restartable.rs"]
pub mod Spawn_Restartable;

#[path = "Supervisor/State.rs"]
pub mod State;

#[path = "Supervisor/Try_Join_Next.rs"]
pub mod Try_Join_Next;

#[path = "Supervisor/Wait_All.rs"]
pub mod Wait_All;

use std::{future::Future, pin::Pin};

use bbtree::unsync::BBTreeMap;

use tokio::task::{AbortHandle, Id, JoinSet};

/// A boxed child factory that can be invoked again after a panic.
pub(super) type Factory<T> = Box<
	dyn FnMut() -> Pin<Box<dyn Future<Output = T> + Send + 'static>>
		+ Send
		+ 'static,

>;

/// Bookkeeping for one tracked child, keyed by its current Tokio task id.
pub(super) struct ChildRecord<T> {

	/// Supervisor-local child id.
	pub(super) id: ChildID,

	/// Restart factory for restartable children; `None` for plain children.
	pub(super) factory: Option<Factory<T>>,

	/// Restarts already spent on this child.
	pub(super) restarts: u32,

	/// Restart budget for this child.
	pub(super) max_restarts: u32,
}

/// A structured owner of child tasks on the current Tokio runtime.
pub struct Supervisor<T> {

	/// Live and finished-but-unjoined child tasks.
	pub(super) tasks: JoinSet<T>,

	/// Child bookkeeping keyed by the current Tokio task id.
	pub(super) children: BBTreeMap<Id, ChildRecord<T>>,

	/// Current abort handles keyed by supervisor-local child id.
	pub(super) handles: BBTreeMap<ChildID, AbortHandle>,

	/// Next supervisor-local child id.
	pub(super) next_id: u64,

	/// Cumulative restarts across every child.
	pub(super) restarts_total: u64,
}

impl<T> Supervisor<T> {

	/// Track one child under its current task id and supervisor-local id.
	pub(super) fn track(
		&mut self,

		task_id: Id,

		child: ChildID,

		record: ChildRecord<T>,

		abort: AbortHandle,
	) {
		self.children.insert(task_id, record);

		self.handles.insert(child, abort);
	}

	/// Stop tracking one task and its abort handle, returning its record.
	pub(super) fn untrack(&mut self, task_id: &Id) -> Option<ChildRecord<T>> {
		let record = self.children.remove(task_id)?;

		self.handles.remove(&record.id);

		Some(record)
	}

	/// Drop all child and abort-handle bookkeeping.
	pub(super) fn clear_tracking(&mut self) {
		self.children.clear();

		self.handles.clear();
	}
}

impl<T> std::fmt::Debug for Supervisor<T> {

	fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
		formatter
			.debug_struct("Supervisor")
			.field("len", &self.tasks.len())
			.field("next_id", &self.next_id)
			.field("restarts", &self.restarts_total)
			.finish()
	}
}
