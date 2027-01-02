//! # Hosted::Time::Scope: one typed cancellation/disposal scope tree
//!
//! ## Contract
//!
//! - `Scope` is a cheaply cloneable handle to one node in a tree of
//!   cancellation/disposal scopes. `New()` is a root over `System_Clock`;
//!   `With_Clock(Clock)` is a root over an injected `Hosted::Time::Clock::Clock`
//!   (tests pass `Arc<Manual_Clock>`).
//! - `Child()` creates a child whose lifetime is nested in the parent: a parent
//!   cancellation cancels every descendant with the same typed `Reason`;
//!   cancelling a child never affects its parent or siblings. A child created
//!   after its parent was cancelled is born cancelled with the parent's reason.
//! - `Cancel()` is `Cancel_With(Reason::Requested)`; `Cancel_With(Reason)`
//!   records the first reason, wakes every waiter, cancels descendants and runs
//!   every registered cleanup exactly once. A second cancellation returns
//!   `false` and changes nothing. `Dispose()` is
//!   `Cancel_With(Reason::Disposed)`.
//! - `Set_Deadline(After)` / `With_Deadline(After)` set a monotonic deadline
//!   measured from the injected clock's `Uptime()` (wall-clock jumps never move
//!   it). A child inherits the tightest deadline of its ancestors;
//!   `Remaining()` reports the time left before that deadline and
//!   `Check()`/`Is_Cancelled()`/`Reason()` expire an elapsed deadline by
//!   cancelling the owning node with `Reason::Deadline`, propagating to its
//!   whole subtree.
//! - `Defer(Cleanup)` registers a cleanup guard and returns a `Cleanup_Guard`:
//!   the cleanup runs once, in LIFO order, when the scope is cancelled or
//!   disposed; `Cleanup_Guard::Run()` runs it immediately; `Disarm()` drops it
//!   without running; dropping an armed guard runs it immediately. The shared
//!   slot makes every path exactly-once, and a cleanup registered on an
//!   already-cancelled scope runs immediately.
//! - `Wait()` resolves with the typed `Reason` when the scope is cancelled
//!   (including a deadline expiry); `Cancelled()` is the `()`-returning wait
//!   used by `Sleep` and existing callers.
//! - `Snapshot()` reports `Cancelled`, `Reason`, `Remaining`, `Children`,
//!   `Cleanups` and `Depth` for observation and tests.
//!
//! ## Limits
//!
//! - Cooperative only: cancellation never interrupts code that does not await
//!   `Wait`/`Cancelled` or poll `Check`/`Is_Cancelled`.
//! - Native targets only (Tokio wake machinery). `Wait` sleeps with the Tokio
//!   timer using the remaining monotonic duration, so an injected
//!   `Manual_Clock` deadline is observed synchronously through `Check`/
//!   `Is_Cancelled` after `Advance`; it does not wake a Tokio sleep by itself.
//! - Cleanup closures run outside every scope lock, children before parents,
//!   and must not capture their own scope strongly (a strong cycle would keep
//!   the scope alive); capture a clone of a different scope or a `Weak` owner.
//! - A cleanup that panics unwinds after its slot was taken; the remaining
//!   cleanup slots of that cancellation are not run (the process unwinds).
//! - Reason is first-writer-wins; a later `Cancel_With` cannot refine the
//!   reason of an already-cancelled scope.
//!
//! Because: cancellation tokens, per-handler `AtomicBool` flags, per-request
//! cleanup lists and `oneshot` reply drop guards were repeated in Hosted,
//! Reactor and Elements; one typed scope tree owns nesting, deadlines, typed
//! reasons, cleanup guards and exactly-once disposal for all of them.

/// Why a scope was cancelled.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Reason {
	/// A caller explicitly requested cancellation.
	Requested,

	/// The scope's (or an ancestor's) monotonic deadline elapsed.
	Deadline,

	/// The owning scope was disposed or dropped.
	Disposed,

	/// The owning service is shutting down.
	Shutdown,

	/// A newer request superseded this work.
	Superseded,

	/// Admission or eviction pressure dropped this work.
	Overloaded,

	/// An external signal (host, transport or peer) requested cancellation.
	External,
}

impl Reason {
	/// Stable lowercase text for logs, ledgers and wire reasons.
	pub fn as_str(&self) -> &'static str {
		match self {
			Self::Requested => "requested",

			Self::Deadline => "deadline",

			Self::Disposed => "disposed",

			Self::Shutdown => "shutdown",

			Self::Superseded => "superseded",

			Self::Overloaded => "overloaded",

			Self::External => "external",
		}
	}
}

impl std::fmt::Display for Reason {
	fn fmt(&self, Formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
		Formatter.write_str(self.as_str())
	}
}

/// One cleanup slot shared between a scope and its guard.
type Cleanup_Slot = Arc<Mutex<Option<Box<dyn FnOnce() + Send>>>>;

/// Mutable state protected by one mutex.
struct State {
	/// First cancellation reason, once cancelled.
	Cancelled: Option<Reason>,

	/// Own monotonic deadline as an absolute `Clock::Uptime()` reading.
	Deadline: Option<Duration>,

	/// Registered cleanup slots in registration order.
	Cleanups: Vec<(u64, Cleanup_Slot)>,

	/// Next cleanup identifier.
	Next_Cleanup: u64,
}

/// State shared by every clone of one scope node.
struct Inner {
	/// Cancellation, deadline and cleanup state.
	State: Mutex<State>,

	/// Wake machinery for asynchronous waiters.
	Token: CancellationToken,

	/// Monotonic time source shared with every descendant.
	Clock: Arc<dyn Clock>,

	/// Parent node; children hold the parent alive.
	Parent: Option<Arc<Inner>>,

	/// Live child nodes (weak, so the parent never keeps a child alive).
	Children: Mutex<Vec<Weak<Inner>>>,
}

/// Cheap cloneable handle to one node in the cancellation/disposal tree.
#[derive(Clone)]
pub struct Scope {
	/// Shared node state.
	Inner: Arc<Inner>,
}

impl Scope {
	/// Creates an uncancelled root scope over the system clock.
	pub fn New() -> Self {
		Self::With_Clock(Arc::new(super::System_Clock::System_Clock::New()))
	}

	/// Creates an uncancelled root scope over an injected clock.
	pub fn With_Clock(Clock: Arc<dyn Clock>) -> Self {
		Self {
			Inner: Arc::new(Inner {
				State: Mutex::new(State {
					Cancelled: None,
					Deadline: None,
					Cleanups: Vec::new(),
					Next_Cleanup: 0,
				}),

				Token: CancellationToken::new(),

				Clock,

				Parent: None,

				Children: Mutex::new(Vec::new()),
			}),
		}
	}

	/// Creates a child scope nested under this one.
	pub fn Child(&self) -> Self {
		let Child = Self {
			Inner: Arc::new(Inner {
				State: Mutex::new(State {
					Cancelled: None,
					Deadline: None,
					Cleanups: Vec::new(),
					Next_Cleanup: 0,
				}),

				Token: CancellationToken::new(),

				Clock: Arc::clone(&self.Inner.Clock),

				Parent: Some(Arc::clone(&self.Inner)),

				Children: Mutex::new(Vec::new()),
			}),
		};

		{
			let mut Children = self
				.Inner
				.Children
				.lock()
				.unwrap_or_else(crate::Poison::Recover::Fn);

			Children.retain(|Child| Child.strong_count() > 0);

			Children.push(Arc::downgrade(&Child.Inner));
		}

		if let Some(Reason) = self.Inner.Cancelled_Reason() {
			Child.Inner.Finish(Reason);
		}

		Child
	}

	/// Returns the parent scope, if this node is not a root.
	pub fn Parent(&self) -> Option<Self> {
		self.Inner
			.Parent
			.as_ref()
			.map(|Parent| Self { Inner: Arc::clone(Parent) })
	}

	/// Permanently cancels this scope and its descendants with
	/// `Reason::Requested`; `true` only for the first cancellation.
	pub fn Cancel(&self) -> bool { self.Inner.Finish(Reason::Requested) }

	/// Permanently cancels this scope and its descendants with `Reason`;
	/// `true` only for the first cancellation.
	pub fn Cancel_With(&self, Reason: Reason) -> bool {
		self.Inner.Finish(Reason)
	}

	/// Disposes this scope: cancels with `Reason::Disposed` and runs every
	/// cleanup; `true` only for the first cancellation.
	pub fn Dispose(&self) -> bool { self.Inner.Finish(Reason::Disposed) }

	/// Sets this node's own monotonic deadline to `After` from the injected
	/// clock's current uptime. Descendants inherit the tightest deadline.
	pub fn Set_Deadline(&self, After: Duration) {
		let At = self.Inner.Clock.Uptime().saturating_add(After);

		self.Inner.Lock().Deadline = Some(At);
	}

	/// Builder form of `Set_Deadline`.
	pub fn With_Deadline(self, After: Duration) -> Self {
		self.Set_Deadline(After);

		self
	}

	/// Time left before the tightest deadline of this node and its ancestors.
	pub fn Remaining(&self) -> Option<Duration> {
		let (Owner, Deadline) = self.Deadline_Owner()?;

		Some(Deadline.saturating_sub(Owner.Inner.Clock.Uptime()))
	}

	/// Whether the tightest deadline has elapsed.
	pub fn Expired(&self) -> bool {
		self.Remaining().is_some_and(|Remaining| Remaining.is_zero())
	}

	/// Expires an elapsed deadline and returns the typed cancellation reason,
	/// or `None` while the scope is still live.
	pub fn Check(&self) -> Option<Reason> {
		if let Some(Reason) = self.Inner.Cancelled_Reason() {
			return Some(Reason);
		}

		// An ancestor may already be cancelled while its eager propagation is
		// still in flight; honour the ancestor reason instead of reporting
		// this child live.
		let mut Ancestor = self.Parent();

		while let Some(Node) = Ancestor {
			if let Some(Reason) = Node.Inner.Cancelled_Reason() {
				self.Inner.Finish(Reason);

				return Some(Reason);
			}

			Ancestor = Node.Parent();
		}

		if let Some((Owner, Deadline)) = self.Deadline_Owner() {
			if Owner.Inner.Clock.Uptime() >= Deadline {
				Owner.Inner.Finish(Reason::Deadline);

				return self
					.Inner
					.Cancelled_Reason()
					.or(Some(Reason::Deadline));
			}
		}

		None
	}

	/// Whether this scope or an ancestor has been cancelled or its deadline
	/// has elapsed.
	pub fn Is_Cancelled(&self) -> bool { self.Check().is_some() }

	/// The typed cancellation reason, or `None` while live.
	pub fn Reason(&self) -> Option<Reason> { self.Check() }

	/// Waits until the scope is cancelled and returns the typed reason.
	pub async fn Wait(&self) -> Reason {
		loop {
			if let Some(Reason) = self.Check() {
				return Reason;
			}

			match self.Remaining() {
				Some(Remaining) if Remaining.is_zero() => {},

				Some(Remaining) => {
					tokio::select! {
						biased;

						() = self.Inner.Token.cancelled() => {},

						() = tokio::time::sleep(Remaining) => {},
					}
				},

				None => {
					self.Inner.Token.cancelled().await;
				},
			}
		}
	}

	/// Waits until the scope is cancelled, discarding the typed reason.
	// swallow-policy: justified: Wait returns the typed cancellation reason;
	// Cancelled only waits
	pub async fn Cancelled(&self) { let _ = self.Wait().await; }

	/// Registers a cleanup that runs once when the scope is cancelled or
	/// disposed (or when the returned guard is run or dropped while armed).
	pub fn Defer<F>(&self, Cleanup: F) -> Cleanup_Guard
	where
		F: FnOnce() + Send + 'static, {
		let Slot: Cleanup_Slot = Arc::new(Mutex::new(Some(Box::new(Cleanup))));

		let Registered = {
			let mut State = self.Inner.Lock();

			if State.Cancelled.is_some() {
				None
			} else {
				let ID = State.Next_Cleanup;

				State.Next_Cleanup = State.Next_Cleanup.wrapping_add(1);

				State.Cleanups.push((ID, Arc::clone(&Slot)));

				Some(ID)
			}
		};

		let Some(ID) = Registered else {
			let Cleanup =
				Slot.lock().unwrap_or_else(crate::Poison::Recover::Fn).take();

			if let Some(Cleanup) = Cleanup {
				Cleanup();
			}

			return Cleanup_Guard {
				Scope: self.clone(),

				ID: 0,

				Slot,

				Armed: false,
			};
		};

		Cleanup_Guard { Scope: self.clone(), ID, Slot, Armed: true }
	}

	/// Number of registered cleanup slots still owned by this scope.
	pub fn Cleanup_Count(&self) -> usize { self.Inner.Lock().Cleanups.len() }

	/// Number of live direct children.
	pub fn Children_Count(&self) -> usize {
		let mut Children = self
			.Inner
			.Children
			.lock()
			.unwrap_or_else(crate::Poison::Recover::Fn);

		Children.retain(|Child| Child.strong_count() > 0);

		Children.len()
	}

	/// Depth of this node in the tree (a root has depth zero).
	pub fn Depth(&self) -> usize {
		let mut Depth = 0usize;

		let mut Current = self.Parent();

		while let Some(Node) = Current {
			Depth += 1;

			Current = Node.Parent();
		}

		Depth
	}

	/// The injected monotonic clock shared by this subtree.
	pub fn Clock(&self) -> Arc<dyn Clock> { Arc::clone(&self.Inner.Clock) }

	/// Immutable observation snapshot of this node.
	pub fn Snapshot(&self) -> Snapshot {
		let Reason = self.Check();

		Snapshot {
			Cancelled: Reason.is_some(),

			Reason,

			Remaining: self.Remaining(),

			Children: self.Children_Count(),

			Cleanups: self.Cleanup_Count(),

			Depth: self.Depth(),
		}
	}

	/// Removes one registered cleanup slot by identifier.
	fn Remove_Cleanup(&self, ID: u64) -> bool {
		let mut State = self.Inner.Lock();

		let Some(Position) =
			State.Cleanups.iter().position(|(Each, _)| *Each == ID)
		else {
			return false;
		};

		State.Cleanups.remove(Position);

		true
	}

	/// Tightest deadline among this node and its ancestors, with its owner.
	fn Deadline_Owner(&self) -> Option<(Scope, Duration)> {
		let mut Best: Option<(Scope, Duration)> = None;

		let mut Current = Some(self.clone());

		while let Some(Node) = Current {
			if let Some(Deadline) = Node.Inner.Lock().Deadline {
				let Better = match &Best {
					Some((_, Existing)) => Deadline < *Existing,

					None => true,
				};

				if Better {
					Best = Some((Node.clone(), Deadline));
				}
			}

			Current = Node.Parent();
		}

		Best
	}
}

impl Default for Scope {
	fn default() -> Self { Self::New() }
}

impl std::fmt::Debug for Scope {
	fn fmt(&self, Formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
		Formatter
			.debug_struct("Scope")
			.field("Cancelled", &self.Is_Cancelled())
			.field("Reason", &self.Reason())
			.field("Remaining", &self.Remaining())
			.finish()
	}
}

/// Immutable observation snapshot of one scope node.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Snapshot {
	/// Whether the node is cancelled (including deadline expiry).
	pub Cancelled: bool,

	/// Typed cancellation reason, when cancelled.
	pub Reason: Option<Reason>,

	/// Time left before the tightest deadline.
	pub Remaining: Option<Duration>,

	/// Number of live direct children.
	pub Children: usize,

	/// Number of cleanup slots still registered.
	pub Cleanups: usize,

	/// Depth in the tree (root is zero).
	pub Depth: usize,
}

/// Armed cleanup guard returned by `Scope::Defer`.
pub struct Cleanup_Guard {
	/// Scope that owns the cleanup slot.
	Scope: Scope,

	/// Slot identifier inside the owning scope.
	ID: u64,

	/// Shared exactly-once cleanup slot.
	Slot: Cleanup_Slot,

	/// Whether the guard still owns the cleanup.
	Armed: bool,
}

impl Cleanup_Guard {
	/// Removes the cleanup without running it; returns whether it was armed.
	pub fn Disarm(mut self) -> bool {
		if !self.Armed {
			return false;
		}

		self.Armed = false;

		let Removed = self.Scope.Remove_Cleanup(self.ID);

		// swallow-policy: justified: taking the already-consumed cleanup slot
		// returns None; idempotent
		let _ =
			self.Slot.lock().unwrap_or_else(crate::Poison::Recover::Fn).take();

		Removed
	}

	/// Runs the cleanup immediately; returns whether it ran now.
	pub fn Run(mut self) -> bool {
		if !self.Armed {
			return false;
		}

		self.Armed = false;

		let _ = self.Scope.Remove_Cleanup(self.ID);

		let Cleanup =
			self.Slot.lock().unwrap_or_else(crate::Poison::Recover::Fn).take();

		match Cleanup {
			Some(Cleanup) => {
				Cleanup();

				true
			},

			None => false,
		}
	}

	/// Whether the cleanup is still armed and unclaimed.
	pub fn Is_Armed(&self) -> bool {
		self.Armed
			&& self
				.Slot
				.lock()
				.unwrap_or_else(crate::Poison::Recover::Fn)
				.is_some()
	}
}

impl Drop for Cleanup_Guard {
	fn drop(&mut self) {
		if !self.Armed {
			return;
		}

		self.Armed = false;

		let _ = self.Scope.Remove_Cleanup(self.ID);

		let Cleanup =
			self.Slot.lock().unwrap_or_else(crate::Poison::Recover::Fn).take();

		if let Some(Cleanup) = Cleanup {
			Cleanup();
		}
	}
}

impl Inner {
	/// Locks the node state, recovering a poisoned guard.
	fn Lock(&self) -> MutexGuard<'_, State> {
		self.State.lock().unwrap_or_else(crate::Poison::Recover::Fn)
	}

	/// Current cancellation reason without deadline evaluation.
	fn Cancelled_Reason(&self) -> Option<Reason> { self.Lock().Cancelled }

	/// Marks this node cancelled with `Reason`, wakes waiters, cancels every
	/// descendant and runs this node's cleanups once in LIFO order.
	fn Finish(&self, Reason: Reason) -> bool {
		let (Cleanups, Children) = {
			let mut State = self.Lock();

			if State.Cancelled.is_some() {
				return false;
			}

			State.Cancelled = Some(Reason);

			let Cleanups = std::mem::take(&mut State.Cleanups);

			drop(State);

			let Children = {
				let mut Children = self
					.Children
					.lock()
					.unwrap_or_else(crate::Poison::Recover::Fn);

				Children.retain(|Child| Child.strong_count() > 0);

				Children.iter().filter_map(Weak::upgrade).collect::<Vec<_>>()
			};

			(Cleanups, Children)
		};

		self.Token.cancel();

		for Child in Children {
			Child.Finish(Reason);
		}

		for (_, Slot) in Cleanups.into_iter().rev() {
			let Cleanup =
				Slot.lock().unwrap_or_else(crate::Poison::Recover::Fn).take();

			if let Some(Cleanup) = Cleanup {
				Cleanup();
			}
		}

		true
	}
}

impl Drop for Inner {
	// swallow-policy: justified: idempotent Finish in Drop; false means already
	// cancelled
	fn drop(&mut self) { let _ = self.Finish(Reason::Disposed); }
}

use std::{
	sync::{Arc, Mutex, MutexGuard, Weak},
	time::Duration,
};

use tokio_util::sync::CancellationToken;

use super::Clock::Clock;
