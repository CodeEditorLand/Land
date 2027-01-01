//! # Reactor::Supervisor::State: report supervision state
//!
//! ## Contract
//!
//! - `len() -> usize` MUST return the number of child tasks still tracked by
//!   the underlying `JoinSet`, including finished-but-unjoined tasks.
//! - `is_empty() -> bool` MUST be true exactly when `len() == 0`.
//! - `restarts() -> u64` MUST return the cumulative number of restarts spent
//!   across every child of this supervisor.
//! - `contains(child) -> bool` MUST report whether the child id is currently
//!   tracked (live or finished-but-unjoined).
//!
//! ## Limits
//!
//! - `len` counts tasks, not children mid-restart: during the synchronous
//!   restart inside `join_next`/`try_join_next` the replacement is spawned
//!   before the method yields, so callers never observe the gap.
//! - `restarts` is cumulative for the supervisor's lifetime and never resets.

use super::ChildID;

impl<T> super::Supervisor<T> {

	/// Number of child tasks still tracked by the set.
	pub fn len(&self) -> usize { self.tasks.len() }

	/// Whether the supervisor tracks no child tasks.
	pub fn is_empty(&self) -> bool { self.tasks.is_empty() }

	/// Cumulative restarts spent across every child.
	pub fn restarts(&self) -> u64 { self.restarts_total }

	/// Whether `child` is currently tracked by this supervisor.
	pub fn contains(&self, child:ChildID) -> bool {
		self.handles.contains_key(&child)
	}
}
