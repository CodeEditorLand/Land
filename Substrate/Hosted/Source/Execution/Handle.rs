//! # Hosted::Execution::Handle: lane registry and bounded spawn/blocking dispatch
//!
//! ## Contract
//!
//! - `New([Interactive, Normal, Background])` builds three independent
//!   semaphores with the given positive capacities, zeroed counters and an
//!   empty in-flight gauge.
//! - `Submit(Lane, Operation)` awaits one `OwnedSemaphorePermit` from that
//!   lane's semaphore, counts the admission, spawns `Operation` directly with
//!   `tokio::spawn` inside `InLane::Scope` and returns its
//!   `JoinHandle<F::Output>`; the permit moves into the spawned task and is
//!   released when the task finishes, panics or is dropped.
//! - `Try_Submit(Lane, Operation)` refuses immediately with `Overloaded` and
//!   counts `Rejected` when no permit is available; it never waits and never
//!   spawns on refusal.
//! - `Submit_Blocking`/`Try_Submit_Blocking` take the same lane permit and run
//!   `Work` on Tokio's blocking pool inside `InLane::Blocking_Scope`; the
//!   permit is held for the whole closure.
//! - `Detached(Lane, Operation)` refuses-or-spawns an async task whose output
//!   is discarded and returns `Overloaded` on refusal.
//! - `Owned(Lane, Operation)` spawns on the current runtime without a lane
//!   permit for owners that already bound their own work (per-sidecar queues);
//!   it returns `None` outside a runtime and counts `Direct` when it spawns.
//! - `Owned_On(Lane, &tokio::runtime::Handle, Operation)` is the
//!   explicit-handle counterpart used by `Spawn::Tauri`: it spawns on the given
//!   handle without a current runtime and counts `Direct` when it spawns.
//! - A settle guard counts exactly one of `Completed`, `Panicked` or `Dropped`
//!   when the task settles and decrements `Tracked` on every path.
//! - `Submit_With(Lane, Backpressure, Operation)` applies the typed
//!   backpressure policy (`Wait` awaits admission, `Refuse` tries once).
//! - `Metrics()` reports the current `Snapshot`.
//!
//! ## Limits
//!
//! - `Submit` waits for admission in the caller's task; it never spawns a
//!   waiter. A caller dropped while waiting releases its `Waiting` count and
//!   spawns nothing.
//! - `Submit`, `Try_Submit`, `Submit_Blocking` and `Detached` require a current
//!   Tokio runtime (`tokio::spawn`'s own contract); only `Owned` reports `None`
//!   outside one, while `Owned_On` takes an explicit handle and needs no
//!   current runtime.
//! - `Try_Submit` panics outside a runtime after acquiring a permit; callers
//!   that may run without a runtime use `Owned` or check `Runtime::Available`.
//! - Dropping the returned `JoinHandle` detaches the task; it does not abort
//!   it. Aborting (or runtime shutdown) drops the future and counts as
//!   `Dropped`. A blocking closure cannot be aborted once it starts.

/// A shared registry of the three bounded execution lanes.
#[derive(Clone)]
pub struct Handle {
	State: Arc<State>,
}

struct State {
	Lanes: [LaneState; 3],

	Tracked: AtomicUsize,
}

struct LaneState {
	Semaphore: Arc<Semaphore>,

	Capacity: usize,

	Waiting: AtomicU64,

	Submitted: AtomicU64,

	Completed: AtomicU64,

	Panicked: AtomicU64,

	Dropped: AtomicU64,

	Rejected: AtomicU64,

	Blocking: AtomicU64,

	Direct: AtomicU64,
}

/// A lane refused a try-admission because all permits were held.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct Overloaded {
	/// The saturated lane.
	pub Lane: Lane,

	/// The lane's configured permit count.
	pub Capacity: usize,
}

impl std::fmt::Display for Overloaded {
	fn fmt(&self, Formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
		write!(
			Formatter,
			"execution lane {:?} is at capacity {}",
			self.Lane, self.Capacity
		)
	}
}

impl std::error::Error for Overloaded {}

/// No Tokio runtime was current for an owned spawn.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct Unavailable;

impl std::fmt::Display for Unavailable {
	fn fmt(&self, Formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
		Formatter.write_str("no Tokio runtime is current for this spawn")
	}
}

impl std::error::Error for Unavailable {}

impl Handle {
	/// Builds a handle with explicit `[Interactive, Normal, Background]`
	/// capacities.
	///
	/// # Panics
	///
	/// Panics when any capacity is zero.
	pub fn New(Capacities: [usize; 3]) -> Self {
		assert!(
			Capacities.iter().all(|Each| *Each > 0),
			"Hosted::Execution lane capacities must be positive"
		);

		Self {
			State: Arc::new(State {
				Lanes: std::array::from_fn(|Index| {
					LaneState {
						Semaphore: Arc::new(Semaphore::new(Capacities[Index])),

						Capacity: Capacities[Index],

						Waiting: AtomicU64::new(0),

						Submitted: AtomicU64::new(0),

						Completed: AtomicU64::new(0),

						Panicked: AtomicU64::new(0),

						Dropped: AtomicU64::new(0),

						Rejected: AtomicU64::new(0),

						Blocking: AtomicU64::new(0),

						Direct: AtomicU64::new(0),
					}
				}),

				Tracked: AtomicUsize::new(0),
			}),
		}
	}

	/// Returns the configured permit count of `Lane`.
	pub fn Capacity(&self, Lane: Lane) -> usize {
		self.State.Lanes[Lane.Index()].Capacity
	}

	/// Awaits admission on `Lane` and spawns `Operation` directly on Tokio.
	pub async fn Submit<F>(
		&self,

		Lane: Lane,

		Operation: F,
	) -> JoinHandle<F::Output>
	where
		F: Future + Send + 'static,
		F::Output: Send + 'static, {
		let Permit = self.Acquire(Lane).await;

		self.Spawn_Admitted(Lane, Permit, Operation)
	}

	/// Refuses immediately with `Overloaded` when `Lane` has no free permit.
	pub fn Try_Submit<F>(
		&self,

		Lane: Lane,

		Operation: F,
	) -> Result<JoinHandle<F::Output>, Overloaded>
	where
		F: Future + Send + 'static,
		F::Output: Send + 'static, {
		let Permit = self
			.Try_Acquire(Lane)
			.ok_or(Overloaded { Lane, Capacity: self.Capacity(Lane) })?;

		Ok(self.Spawn_Admitted(Lane, Permit, Operation))
	}

	/// Awaits admission on `Lane` and runs `Work` on Tokio's blocking pool.
	pub async fn Submit_Blocking<F, T>(
		&self,

		Lane: Lane,

		Work: F,
	) -> JoinHandle<T>
	where
		F: FnOnce() -> T + Send + 'static,
		T: Send + 'static, {
		let Permit = self.Acquire(Lane).await;

		self.Spawn_Blocking_Admitted(Lane, Permit, Work)
	}

	/// Refuses immediately with `Overloaded` when `Lane` has no free permit.
	pub fn Try_Submit_Blocking<F, T>(
		&self,

		Lane: Lane,

		Work: F,
	) -> Result<JoinHandle<T>, Overloaded>
	where
		F: FnOnce() -> T + Send + 'static,
		T: Send + 'static, {
		let Permit = self
			.Try_Acquire(Lane)
			.ok_or(Overloaded { Lane, Capacity: self.Capacity(Lane) })?;

		Ok(self.Spawn_Blocking_Admitted(Lane, Permit, Work))
	}

	/// Refuses-or-spawns an async task whose output is discarded.
	pub fn Detached<F>(
		&self,

		Lane: Lane,

		Operation: F,
	) -> Result<(), Overloaded>
	where
		F: Future<Output = ()> + Send + 'static, {
		let Permit = self
			.Try_Acquire(Lane)
			.ok_or(Overloaded { Lane, Capacity: self.Capacity(Lane) })?;

		let _Joined = self.Spawn_Admitted(Lane, Permit, Operation);

		Ok(())
	}

	/// Spawns on the current runtime without a lane permit.
	///
	/// Returns `None` when no runtime is current; an owner that already bounds
	/// its own work (for example a per-sidecar FIFO worker) uses this so the
	/// spawn still goes through the one execution owner.
	pub fn Owned<F>(
		&self,

		Lane: Lane,

		Operation: F,
	) -> Option<JoinHandle<F::Output>>
	where
		F: Future + Send + 'static,
		F::Output: Send + 'static, {
		let Runtime = super::Runtime::Current()?;

		self.State.Lanes[Lane.Index()].Direct.fetch_add(1, Ordering::Relaxed);

		Some(Runtime.spawn(super::InLane::Scope(Operation)))
	}

	/// Spawns on an explicit runtime handle without a lane permit.
	///
	/// Used by `Hosted::Execution::Spawn::Tauri` for work scheduled on the
	/// runtime handle registered with Tauri's async runtime, which may be
	/// called outside a current Tokio context.
	pub fn Owned_On<F>(
		&self,

		Lane: Lane,

		Runtime: &tokio::runtime::Handle,

		Operation: F,
	) -> JoinHandle<F::Output>
	where
		F: Future + Send + 'static,
		F::Output: Send + 'static, {
		self.State.Lanes[Lane.Index()].Direct.fetch_add(1, Ordering::Relaxed);

		Runtime.spawn(super::InLane::Scope(Operation))
	}

	/// Applies `Backpressure` to one submission on `Lane`.
	pub async fn Submit_With<F>(
		&self,

		Lane: Lane,

		Backpressure: super::Spawn::Backpressure,

		Operation: F,
	) -> Result<JoinHandle<F::Output>, Overloaded>
	where
		F: Future + Send + 'static,
		F::Output: Send + 'static, {
		match Backpressure {
			super::Spawn::Backpressure::Wait => {
				Ok(self.Submit(Lane, Operation).await)
			},

			super::Spawn::Backpressure::Refuse => {
				self.Try_Submit(Lane, Operation)
			},
		}
	}

	/// Returns a snapshot of lane admission and settlement metrics.
	pub fn Metrics(&self) -> Metrics::Snapshot {
		let Lane_Snapshot = |Index: usize| {
			let LaneState = &self.State.Lanes[Index];

			let Active = LaneState
				.Capacity
				.saturating_sub(LaneState.Semaphore.available_permits());

			Metrics::LaneSnapshot {
				Capacity: LaneState.Capacity,

				Active,

				Waiting: LaneState.Waiting.load(Ordering::Relaxed) as usize,

				Submitted: LaneState.Submitted.load(Ordering::Relaxed),

				Completed: LaneState.Completed.load(Ordering::Relaxed),

				Panicked: LaneState.Panicked.load(Ordering::Relaxed),

				Dropped: LaneState.Dropped.load(Ordering::Relaxed),

				Rejected: LaneState.Rejected.load(Ordering::Relaxed),

				Blocking: LaneState.Blocking.load(Ordering::Relaxed),
			}
		};

		let Direct = self
			.State
			.Lanes
			.iter()
			.map(|LaneState| LaneState.Direct.load(Ordering::Relaxed))
			.sum();

		Metrics::Snapshot {
			Interactive: Lane_Snapshot(Lane::Interactive.Index()),

			Normal: Lane_Snapshot(Lane::Normal.Index()),

			Background: Lane_Snapshot(Lane::Background.Index()),

			Tracked: self.State.Tracked.load(Ordering::Relaxed),

			Direct,
		}
	}

	/// Awaits one permit, counting the waiter until admission or cancellation.
	async fn Acquire(&self, Lane: Lane) -> OwnedSemaphorePermit {
		let LaneState = &self.State.Lanes[Lane.Index()];

		LaneState.Waiting.fetch_add(1, Ordering::Relaxed);

		let Waiting = WaitingGuard(&LaneState.Waiting);

		let Semaphore = Arc::clone(&LaneState.Semaphore);

		let Permit = Semaphore
			.acquire_owned()
			.await
			.expect("Hosted::Execution admission semaphore is never closed");

		drop(Waiting);

		Permit
	}

	/// Tries one permit immediately; counts `Rejected` on refusal.
	fn Try_Acquire(&self, Lane: Lane) -> Option<OwnedSemaphorePermit> {
		let LaneState = &self.State.Lanes[Lane.Index()];

		match Arc::clone(&LaneState.Semaphore).try_acquire_owned() {
			Ok(Permit) => Some(Permit),

			Err(_) => {
				LaneState.Rejected.fetch_add(1, Ordering::Relaxed);

				None
			},
		}
	}

	/// Spawns an admitted async task holding `Permit`.
	fn Spawn_Admitted<F>(
		&self,

		Lane: Lane,

		Permit: OwnedSemaphorePermit,

		Operation: F,
	) -> JoinHandle<F::Output>
	where
		F: Future + Send + 'static,
		F::Output: Send + 'static, {
		self.State.Lanes[Lane.Index()]
			.Submitted
			.fetch_add(1, Ordering::Relaxed);

		self.State.Tracked.fetch_add(1, Ordering::Relaxed);

		let Guard = SettleGuard {
			State: Arc::clone(&self.State),

			Lane,

			Finished: false,
		};

		tokio::spawn(super::InLane::Scope(async move {
			let mut Guard = Guard;

			let Output = Operation.await;

			Guard.Finished = true;

			drop(Guard);

			drop(Permit);

			Output
		}))
	}

	/// Spawns an admitted blocking task holding `Permit`.
	fn Spawn_Blocking_Admitted<F, T>(
		&self,

		Lane: Lane,

		Permit: OwnedSemaphorePermit,

		Work: F,
	) -> JoinHandle<T>
	where
		F: FnOnce() -> T + Send + 'static,
		T: Send + 'static, {
		let LaneState = &self.State.Lanes[Lane.Index()];

		LaneState.Submitted.fetch_add(1, Ordering::Relaxed);

		LaneState.Blocking.fetch_add(1, Ordering::Relaxed);

		self.State.Tracked.fetch_add(1, Ordering::Relaxed);

		let Guard = SettleGuard {
			State: Arc::clone(&self.State),

			Lane,

			Finished: false,
		};

		tokio::task::spawn_blocking(move || {
			let mut Guard = Guard;

			let _Permit = Permit;

			let Output = super::InLane::Blocking_Scope(Work);

			Guard.Finished = true;

			drop(Guard);

			Output
		})
	}
}

struct WaitingGuard<'a>(&'a AtomicU64);

impl Drop for WaitingGuard<'_> {
	fn drop(&mut self) { self.0.fetch_sub(1, Ordering::Relaxed); }
}

struct SettleGuard {
	State: Arc<State>,

	Lane: Lane,

	Finished: bool,
}

impl Drop for SettleGuard {
	fn drop(&mut self) {
		let LaneState = &self.State.Lanes[self.Lane.Index()];

		if self.Finished {
			LaneState.Completed.fetch_add(1, Ordering::Relaxed);
		} else if std::thread::panicking() {
			LaneState.Panicked.fetch_add(1, Ordering::Relaxed);
		} else {
			LaneState.Dropped.fetch_add(1, Ordering::Relaxed);
		}

		self.State.Tracked.fetch_sub(1, Ordering::Relaxed);
	}
}

#[cfg(test)]
mod Test {
	use std::sync::Arc;

	use tokio::sync::Semaphore;

	use super::Handle;
	use crate::Execution::{InLane, Lane::ExecutionLane as Lane};

	#[tokio::test]
	async fn Submit_Typed_Output_And_Release_Permit() {
		let Lanes = Handle::New([1, 1, 1]);

		assert_eq!(
			Lanes.Submit(Lane::Normal, async { 7_u32 }).await.await.unwrap(),
			7
		);

		let Snapshot = Lanes.Metrics();

		assert_eq!(Snapshot.Normal.Submitted, 1);

		assert_eq!(Snapshot.Normal.Completed, 1);

		assert_eq!(Snapshot.Normal.Active, 0);

		assert_eq!(Snapshot.Tracked, 0);
	}

	#[tokio::test]
	async fn Refuse_And_Count_Rejected_When_Full() {
		let Lanes = Handle::New([1, 1, 1]);

		let Gate = Arc::new(Semaphore::new(0));

		let FirstGate = Arc::clone(&Gate);

		let First = Lanes
			.Submit(Lane::Interactive, async move {
				let _Permit = FirstGate.acquire().await.unwrap();

				1_u32
			})
			.await;

		while Lanes.Metrics().Interactive.Active != 1 {
			tokio::task::yield_now().await;
		}

		assert!(Lanes.Try_Submit(Lane::Interactive, async { 2_u32 }).is_err());

		assert_eq!(Lanes.Metrics().Interactive.Rejected, 1);

		Gate.add_permits(1);

		assert_eq!(First.await.unwrap(), 1);

		assert_eq!(Lanes.Metrics().Tracked, 0);
	}

	#[tokio::test]
	async fn Admit_Blocking_Work_Inside_A_Lane() {
		let Lanes = Handle::New([1, 1, 1]);

		let Inside = Lanes
			.Submit_Blocking(Lane::Background, || InLane::Fn())
			.await
			.await
			.unwrap();

		assert!(Inside);

		let Snapshot = Lanes.Metrics();

		assert_eq!(Snapshot.Background.Blocking, 1);

		assert_eq!(Snapshot.Background.Completed, 1);

		assert_eq!(Snapshot.Tracked, 0);
	}

	#[tokio::test]
	async fn Spawn_Owned_Without_A_Lane_Permit_And_Count_Direct() {
		let Lanes = Handle::New([1, 1, 1]);

		let Task = Lanes
			.Owned(Lane::Background, async { 5_u32 })
			.expect("a runtime is current");

		assert_eq!(Task.await.unwrap(), 5);

		assert_eq!(Lanes.Metrics().Direct, 1);

		assert_eq!(Lanes.Metrics().Background.Submitted, 0);
	}

	#[test]
	fn Return_None_For_Owned_Outside_A_Runtime() {
		let Lanes = Handle::New([1, 1, 1]);

		assert!(Lanes.Owned(Lane::Background, async {}).is_none());
	}
}

use std::{
	future::Future,
	sync::{
		Arc,
		atomic::{AtomicU64, AtomicUsize, Ordering},
	},
};

use tokio::{
	sync::{OwnedSemaphorePermit, Semaphore},
	task::JoinHandle,
};

use super::{Lane::ExecutionLane as Lane, Metrics};
