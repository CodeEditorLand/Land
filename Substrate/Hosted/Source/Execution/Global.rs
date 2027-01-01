//! # Hosted::Execution::Global: process-wide lane handle
//!
//! ## Contract
//!
//! - `Fn()` initializes the process-wide `Handle` once with
//!   `[Capacity::Fn(Interactive), Capacity::Fn(Normal),
//!   Capacity::Fn(Background)]` and returns the same handle afterwards.
//! - `Submit`, `Try_Submit`, `Submit_Blocking` and `Try_Submit_Blocking`
//!   delegate to the process-wide handle and keep the typed future unboxed.
//!
//! ## Limits
//!
//! - The handle is process-wide and never shut down; its semaphores stay open
//!   for the process lifetime.

/// Returns the process-wide bounded lane handle, initializing it once.
pub fn Fn() -> &'static Handle {

	static GLOBAL:OnceLock<Handle> = OnceLock::new();

	GLOBAL.get_or_init(|| {
		Handle::New([
			Capacity::Fn(Lane::Interactive),

			Capacity::Fn(Lane::Normal),

			Capacity::Fn(Lane::Background),
		])
	})
}

/// Awaits admission on the process-wide `Lane` and spawns `Operation` directly.
pub async fn Submit<F>(Lane:Lane, Operation:F) -> JoinHandle<F::Output>
where
	F: Future + Send + 'static,

	F::Output: Send + 'static, {

	Fn().Submit(Lane, Operation).await
}

/// Refuses-or-spawns `Operation` on the process-wide `Lane`.
pub fn Try_Submit<F>(
	Lane:Lane,

	Operation:F,
) -> Result<JoinHandle<F::Output>, Overloaded>
where
	F: Future + Send + 'static,

	F::Output: Send + 'static, {

	Fn().Try_Submit(Lane, Operation)
}

/// Awaits admission on the process-wide `Lane` and runs `Work` blocking.
pub async fn Submit_Blocking<F, T>(Lane:Lane, Work:F) -> JoinHandle<T>
where
	F: FnOnce() -> T + Send + 'static,

	T: Send + 'static, {

	Fn().Submit_Blocking(Lane, Work).await
}

/// Refuses-or-runs `Work` blocking on the process-wide `Lane`.
pub fn Try_Submit_Blocking<F, T>(
	Lane:Lane,

	Work:F,
) -> Result<JoinHandle<T>, Overloaded>
where
	F: FnOnce() -> T + Send + 'static,

	T: Send + 'static, {

	Fn().Try_Submit_Blocking(Lane, Work)
}

use std::sync::OnceLock;

use tokio::task::JoinHandle;

use super::{
	Capacity,
	Handle::{Handle, Overloaded},
	Lane::ExecutionLane as Lane,
};
