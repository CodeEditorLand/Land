//! # Hosted::Execution::Spawn: typed spawn policy over the bounded lanes
//!
//! ## Contract
//!
//! - `Admission::{Lane, Owned}` names whether work takes a bounded lane permit
//!   or is already bounded by its owner (per-sidecar FIFO queues).
//! - `Backpressure::{Wait, Refuse}` names whether a saturated lane delays the
//!   caller or refuses immediately with `Overloaded`.
//! - `Policy` pairs the lane, admission, backpressure, optional cooperative
//!   `Cancellation` and optional total `Timeout`.
//! - `Submit(Policy, Operation)` returns a `JoinHandle<Outcome<T>>`:
//!   `Completed(T)` on success, `Cancelled` when the token/scope wins before
//!   the operation finishes, `TimedOut` when the total deadline elapses or when
//!   the attached scope's own monotonic deadline wins. A lane refusal is
//!   `Refused::Overloaded`; an owned spawn without a current runtime is
//!   `Refused::Unavailable`. Cancellation is biased ahead of the deadline and
//!   the operation.
//! - `Async`/`Blocking` await lane admission (`Wait`); `Try_Async`/
//!   `Try_Blocking` refuse immediately (`Refuse`); `Detached` refuses-or-
//!   spawns a `()` task; `Owned` spawns on the current runtime without a lane
//!   permit and returns `Unavailable` outside one.
//! - `Cancellable(Lane, Token, Operation)` returns `Some(output)` when the
//!   operation wins and `None` when `Token` wins; `Timed(Lane, Limit,
//!   Operation)` returns `Ok(output)` or `Err(Elapsed)`.
//! - `Available()` reports whether a Tokio runtime is current.
//! - `Tauri(Lane, Operation)` and `Tauri_Blocking(Lane, Work)` schedule on the
//!   runtime handle registered through `Runtime::Tauri_Handle_Of` (falling back
//!   to the shared runtime handle), so Tauri commands and app-lifecycle hooks
//!   that run outside a current Tokio context still go through the owner.
//! - `Scoped(Stack_Bytes, Work)` runs `Work` on a scoped thread with an
//!   explicit stack size and joins it before returning: `Ok(Ok(value))` when
//!   the thread ran, `Ok(Err(_))` when `Work` panicked, and `Err(_)` when the
//!   OS refused the thread. It is the owner entry point for a blocking library
//!   that must stay off the caller's pool threads (for example a compiler that
//!   installs its own worker pool) and still needs a custom stack size.
//! - `Thread(Name, Stack_Bytes, Work)` spawns one named OS thread with an
//!   optional explicit stack size (zero keeps the platform default) and returns
//!   its join handle; it is the owner entry for a long-lived blocking watcher
//!   thread that the caller keeps and joins on shutdown.
//!
//! ## Limits
//!
//! - Cancellation is cooperative at await points; it never interrupts a running
//!   blocking closure.
//! - A timeout bounds only the spawned future; a blocking closure started
//!   before the deadline keeps running and its late result is discarded by the
//!   caller.
//! - `Async`/`Blocking`/`Detached` require a current runtime; `Owned` reports
//!   its absence as `Unavailable`, and `Tauri`/`Tauri_Blocking` use the
//!   registered Tauri handle without requiring a current runtime.
//! - Lane admission happens in the caller before the task starts; a dropped
//!   caller spawns nothing.

/// Whether work takes a lane permit or is already bounded by its owner.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Admission {
	/// Take one permit from the lane's bounded semaphore.
	Lane,

	/// The owner already bounds this work; spawn without a lane permit.
	Owned,
}

/// What a saturated lane does to a new submission.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Backpressure {
	/// Wait in the caller until a permit is free.
	Wait,

	/// Refuse immediately with `Overloaded`.
	Refuse,
}

/// A typed spawn policy.
#[derive(Clone, Debug)]
pub struct Policy {
	/// Admission lane for metrics and lane-permit admission.
	pub Lane: Lane,

	/// Lane-permit or owner-bounded admission.
	pub Admission: Admission,

	/// Wait or refuse when the lane is saturated.
	pub Backpressure: Backpressure,

	/// Optional cooperative cancellation token.
	pub Cancellation: Option<Cancellation>,

	/// Optional total deadline for the spawned operation.
	pub Timeout: Option<Duration>,
}

impl Policy {
	/// A lane-admitted policy that waits for a permit.
	pub fn Lane(Lane: Lane) -> Self {
		Self {
			Lane,

			Admission: Admission::Lane,

			Backpressure: Backpressure::Wait,

			Cancellation: None,

			Timeout: None,
		}
	}

	/// An owner-bounded policy that spawns without a lane permit.
	pub fn Owned(Lane: Lane) -> Self {
		Self {
			Lane,

			Admission: Admission::Owned,

			Backpressure: Backpressure::Wait,

			Cancellation: None,

			Timeout: None,
		}
	}

	/// Refuse instead of waiting when the lane is saturated.
	pub fn Refuse(mut self) -> Self {
		self.Backpressure = Backpressure::Refuse;

		self
	}

	/// Attach a cooperative cancellation token.
	pub fn Cancellable(mut self, Token: Cancellation) -> Self {
		self.Cancellation = Some(Token);

		self
	}

	/// Attach a total deadline.
	pub fn Timed(mut self, Limit: Duration) -> Self {
		self.Timeout = Some(Limit);

		self
	}
}

/// The settled outcome of a policy-driven spawn.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Outcome<T> {
	/// The operation completed with its value.
	Completed(T),

	/// The cancellation token won before the operation completed.
	Cancelled,

	/// The total deadline elapsed before the operation completed.
	TimedOut,
}

impl<T> Outcome<T> {
	/// Whether the operation completed.
	pub fn is_completed(&self) -> bool { matches!(self, Self::Completed(_)) }

	/// The produced value when the operation completed.
	pub fn value(self) -> Option<T> {
		match self {
			Self::Completed(Value) => Some(Value),

			Self::Cancelled | Self::TimedOut => None,
		}
	}
}

/// Why a spawn was refused before it started.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Refused {
	/// The lane had no free permit and `Backpressure::Refuse` applied.
	Overloaded(Overloaded),

	/// An owned spawn found no current Tokio runtime.
	Unavailable,
}

impl std::fmt::Display for Refused {
	fn fmt(&self, Formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
		match self {
			Self::Overloaded(Reason) => {
				std::fmt::Display::fmt(Reason, Formatter)
			},

			Self::Unavailable => {
				std::fmt::Display::fmt(&Unavailable, Formatter)
			},
		}
	}
}

impl std::error::Error for Refused {}

impl From<Overloaded> for Refused {
	fn from(Reason: Overloaded) -> Self { Self::Overloaded(Reason) }
}

impl From<Unavailable> for Refused {
	fn from(_: Unavailable) -> Self { Self::Unavailable }
}

/// Submits `Operation` under `Policy`.
pub async fn Submit<F>(
	Policy: Policy,

	Operation: F,
) -> Result<JoinHandle<Outcome<F::Output>>, Refused>
where
	F: Future + Send + 'static,
	F::Output: Send + 'static, {
	let Lane = Policy.Lane;

	let Token = Policy.Cancellation.clone();

	let Limit = Policy.Timeout;

	let Mode = Policy.Admission;

	let Pressure = Policy.Backpressure;

	let Wrapped = async move {
		let Run = async {
			match Limit {
				Some(Limit) => {
					match tokio::time::timeout(Limit, Operation).await {
						Ok(Output) => Outcome::Completed(Output),

						Err(_) => Outcome::TimedOut,
					}
				},

				None => Outcome::Completed(Operation.await),
			}
		};

		match Token {
			Some(Token) => {
				tokio::select! {
					biased;

					Reason = Token.Wait() => match Reason {
						crate::Time::Scope::Reason::Deadline => {
							Outcome::TimedOut
						},

						_ => Outcome::Cancelled,
					},

					Output = Run => Output,
				}
			},

			None => Run.await,
		}
	};

	match Mode {
		Admission::Owned => {
			super::Global::Fn().Owned(Lane, Wrapped).ok_or(Refused::Unavailable)
		},

		Admission::Lane => {
			super::Global::Fn()
				.Submit_With(Lane, Pressure, Wrapped)
				.await
				.map_err(Refused::Overloaded)
		},
	}
}

/// Awaits lane admission and spawns `Operation`, keeping its typed output.
pub async fn Async<F>(Lane: Lane, Operation: F) -> JoinHandle<F::Output>
where
	F: Future + Send + 'static,
	F::Output: Send + 'static, {
	super::Global::Submit(Lane, Operation).await
}

/// Refuses-or-spawns `Operation` on `Lane`, keeping its typed output.
pub fn Try_Async<F>(
	Lane: Lane,

	Operation: F,
) -> Result<JoinHandle<F::Output>, Overloaded>
where
	F: Future + Send + 'static,
	F::Output: Send + 'static, {
	super::Global::Try_Submit(Lane, Operation)
}

/// Awaits lane admission and runs `Work` on the blocking pool.
pub async fn Blocking<F, T>(Lane: Lane, Work: F) -> JoinHandle<T>
where
	F: FnOnce() -> T + Send + 'static,
	T: Send + 'static, {
	super::Global::Submit_Blocking(Lane, Work).await
}

/// Runs `Work` on a scoped thread with an explicit stack size and joins it.
///
/// The caller blocks in the join, so a blocking library that installs its own
/// worker pool never lets the caller's pool threads steal another job while it
/// runs. Returns `Ok(Ok(value))` when `Work` ran, `Ok(Err(_))` when `Work`
/// panicked, and `Err(_)` when the OS refused the thread.
pub fn Scoped<F, T>(
	Stack_Bytes: usize,

	Work: F,
) -> std::io::Result<std::thread::Result<T>>
where
	F: FnOnce() -> T + Send,
	T: Send, {
	std::thread::scope(|Scope| {
		let Handle = std::thread::Builder::new()
			.stack_size(Stack_Bytes)
			.spawn_scoped(Scope, Work)?;

		Ok(Handle.join())
	})
}

/// Spawns one named OS thread and returns its join handle.
///
/// `Stack_Bytes` zero keeps the platform default stack; a positive value sets
/// the explicit stack size. The caller owns the join handle and decides when
/// to join; this is the owner entry for a long-lived blocking watcher thread
/// that must stay off the Tokio and Rayon pools.
///
/// # Errors
///
/// Returns the OS error when the thread cannot be created.
pub fn Thread<F, T>(
	Name: &str,

	Stack_Bytes: usize,

	Work: F,
) -> std::io::Result<std::thread::JoinHandle<T>>
where
	F: FnOnce() -> T + Send + 'static,
	T: Send + 'static, {
	let mut Builder = std::thread::Builder::new().name(Name.to_string());

	if Stack_Bytes > 0 {
		Builder = Builder.stack_size(Stack_Bytes);
	}

	Builder.spawn(Work)
}

/// Refuses-or-runs `Work` on the blocking pool.
pub fn Try_Blocking<F, T>(
	Lane: Lane,

	Work: F,
) -> Result<JoinHandle<T>, Overloaded>
where
	F: FnOnce() -> T + Send + 'static,
	T: Send + 'static, {
	super::Global::Try_Submit_Blocking(Lane, Work)
}

/// Refuses-or-spawns a detached `()` task on `Lane`.
pub fn Detached<F>(Lane: Lane, Operation: F) -> Result<(), Overloaded>
where
	F: Future<Output = ()> + Send + 'static, {
	super::Global::Fn().Detached(Lane, Operation)
}

/// Spawns on the current runtime without a lane permit.
pub fn Owned<F>(
	Lane: Lane,

	Operation: F,
) -> Result<JoinHandle<F::Output>, Unavailable>
where
	F: Future + Send + 'static,
	F::Output: Send + 'static, {
	super::Global::Fn().Owned(Lane, Operation).ok_or(Unavailable)
}

/// Spawns `Operation` on the process-wide Tauri/shared runtime handle.
///
/// Tauri commands and app-lifecycle hooks may run outside a current Tokio
/// runtime context; this entry schedules on the handle registered through
/// `Runtime::Tauri_Handle_Of` (falling back to the shared runtime handle), so
/// no current-runtime check is required and it never panics for lack of a
/// runtime context.
pub fn Tauri<F>(Lane: Lane, Operation: F) -> JoinHandle<F::Output>
where
	F: Future + Send + 'static,
	F::Output: Send + 'static, {
	super::Global::Fn().Owned_On(
		Lane,
		&super::Runtime::Tauri_Handle(),
		Operation,
	)
}

/// Runs `Work` on the blocking pool of the Tauri/shared runtime handle.
///
/// The blocking counterpart of `Tauri`: uses the registered handle's blocking
/// pool (bounded by the Tokio runtime topology) without needing a current
/// runtime context.
pub fn Tauri_Blocking<F, T>(Lane: Lane, Work: F) -> JoinHandle<T>
where
	F: FnOnce() -> T + Send + 'static,
	T: Send + 'static, {
	let _ = Lane;

	super::Runtime::Tauri_Handle().spawn_blocking(Work)
}

/// Awaits lane admission and races `Operation` against `Token`.
pub async fn Cancellable<F>(
	Lane: Lane,

	Token: Cancellation,

	Operation: F,
) -> JoinHandle<Option<F::Output>>
where
	F: Future + Send + 'static,
	F::Output: Send + 'static, {
	super::Global::Submit(Lane, async move {
		tokio::select! {
			biased;

			() = Token.Cancelled() => None,

			Output = Operation => Some(Output),
		}
	})
	.await
}

/// Awaits lane admission and bounds `Operation` by `Limit`.
pub async fn Timed<F>(
	Lane: Lane,

	Limit: Duration,

	Operation: F,
) -> JoinHandle<Result<F::Output, Elapsed>>
where
	F: Future + Send + 'static,
	F::Output: Send + 'static, {
	super::Global::Submit(Lane, async move {
		tokio::time::timeout(Limit, Operation).await
	})
	.await
}

/// Whether a Tokio runtime is current on this thread.
pub fn Available() -> bool { super::Runtime::Available() }

#[cfg(test)]
mod Test {
	use std::{sync::Arc, time::Duration};

	use super::{Outcome, Policy, Submit, Unavailable};
	use crate::{Execution::Lane::ExecutionLane as Lane, Time::Scope::Scope as Cancellation};

	#[tokio::test]
	async fn Complete_Policy_With_Its_Typed_Value() {
		let Joined = Submit(Policy::Lane(Lane::Normal), async { 7_u32 })
			.await
			.expect("lane admits the task");

		assert_eq!(Joined.await.unwrap(), Outcome::Completed(7));
	}

	#[tokio::test]
	async fn Report_Cancellation_Before_The_Operation() {
		let Token = Cancellation::New();

		Token.Cancel();

		let Joined =
			Submit(Policy::Lane(Lane::Normal).Cancellable(Token), async {
				7_u32
			})
			.await
			.expect("lane admits the task");

		assert_eq!(Joined.await.unwrap(), Outcome::Cancelled);
	}

	#[tokio::test]
	async fn Report_The_Total_Deadline() {
		let Joined = Submit(
			Policy::Lane(Lane::Normal).Timed(Duration::from_millis(1)),
			std::future::pending::<u32>(),
		)
		.await
		.expect("lane admits the task");

		assert_eq!(Joined.await.unwrap(), Outcome::TimedOut);
	}

	#[tokio::test]
	async fn Report_A_Scope_Deadline() {
		use crate::Time::{Manual_Clock::Manual_Clock, Scope::Scope};

		let Manual = Arc::new(Manual_Clock::New(0));

		let Token = Scope::With_Clock(Manual.clone());

		Token.Set_Deadline(Duration::ZERO);

		let Joined =
			Submit(Policy::Lane(Lane::Normal).Cancellable(Token), async {
				7_u32
			})
			.await
			.expect("lane admits the task");

		assert_eq!(Joined.await.unwrap(), Outcome::TimedOut);
	}

	#[test]
	fn Refuse_Owned_Outside_A_Runtime_As_Unavailable() {
		assert!(matches!(
			super::Owned(Lane::Background, async {}),
			Err(Unavailable)
		));
	}
}

use std::{future::Future, time::Duration};

use tokio::{task::JoinHandle, time::error::Elapsed};

use super::Handle::{Overloaded, Unavailable};
use super::Lane::ExecutionLane as Lane;
use crate::Time::Scope::Scope as Cancellation;
