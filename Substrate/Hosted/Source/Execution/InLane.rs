//! # Hosted::Execution::InLane: is this an admitted execution task?
//!
//! ## Contract
//!
//! - `Fn() -> bool`: true when the current task is executing inside an admitted
//!   async lane task spawned by `Handle::Submit`/`Handle::Try_Submit`, inside
//!   an owned spawn, or inside a blocking task spawned by
//!   `Handle::Submit_Blocking`.
//! - `Scope(Operation)` runs an async `Operation` with the task-local marker
//!   set; every admitted async task is wrapped in it.
//! - `Blocking_Scope(Work)` runs a blocking closure with the thread-local
//!   marker set; every admitted blocking task is wrapped in it.
//!
//! ## Limits
//!
//! - The async marker is a Tokio task-local: it does not propagate to tasks
//!   spawned from inside a lane task, and `Fn()` is false outside any lane
//!   task.
//! - The blocking marker is a thread-local on the blocking worker; it is
//!   cleared on return and on unwind and does not leak to later closures on the
//!   same worker.

tokio::task_local! {
	static INSIDE_LANE:();
}

thread_local! {
	static INSIDE_BLOCKING:std::cell::Cell<bool> = std::cell::Cell::new(false);
}

/// True when the current task or blocking closure is an admitted task.
pub fn Fn() -> bool {
	INSIDE_LANE.try_with(|_| ()).is_ok()
		|| INSIDE_BLOCKING.with(|Flag| Flag.get())
}

/// Runs `Operation` with the async in-lane marker set.
pub async fn Scope<F: Future>(Operation: F) -> F::Output {
	INSIDE_LANE.scope((), Operation).await
}

/// Runs `Work` with the blocking in-lane marker set.
pub fn Blocking_Scope<F: FnOnce() -> R, R>(Work: F) -> R {
	struct Reset;

	impl Drop for Reset {
		fn drop(&mut self) { INSIDE_BLOCKING.with(|Flag| Flag.set(false)); }
	}

	INSIDE_BLOCKING.with(|Flag| Flag.set(true));

	let _Reset = Reset;

	Work()
}

use std::future::Future;
