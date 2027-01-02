//! # Hosted::Debounce::Timer::Timer: one owned Tokio timer for generation-checked ticks
//!
//! ## Contract
//!
//! - `New()` / `Default`: no armed timer, not disposed.
//! - `Arm(Delay, Generation, Wake) -> bool`: aborts any previous timer task,
//!   then, unless disposed and when called inside a Tokio runtime, spawns one
//!   task that sleeps `Delay` and calls `Wake(Generation)` once. Returns
//!   whether a task was armed.
//! - `Disarm() -> bool`: aborts and forgets the task; returns whether one was
//!   present.
//! - `Dispose() -> bool`: marks the timer disposed and disarms it; later `Arm`
//!   calls return `false`.
//! - `Is_Armed()`, `Generation()`, `Is_Disposed()`: read-only views.
//! - `Drop`: disarms so a dropped owner leaves no sleeping task behind.
//!
//! ## Limits
//!
//! - The wake callback runs on the timer task; an owner that needs to send into
//!   an async mailbox spawns or awaits from inside the callback.
//! - `Arm` outside a Tokio runtime arms nothing and returns `false`.

use std::time::Duration;

use tokio::task::JoinHandle;

/// Owned single-shot timer task.
#[derive(Default)]
pub struct Timer {
	/// The sleeping task, when armed.
	Task: Option<JoinHandle<()>>,

	/// Generation carried by the armed task.
	Generation: Option<u64>,

	/// Permanent disposed flag set by `Dispose`.
	Disposed: bool,
}

impl Timer {
	/// An idle timer.
	pub fn New() -> Self { Self::default() }

	/// Arms (or re-arms) the timer to call `Wake(Generation)` after `Delay`.
	pub fn Arm<Wake>(
		&mut self,

		Delay: Duration,

		Generation: u64,

		Wake: Wake,
	) -> bool
	where
		Wake: FnOnce(u64) + Send + 'static, {
		self.Disarm();

		if self.Disposed {
			return false;
		}

		let Ok(Runtime) = tokio::runtime::Handle::try_current() else {
			return false;
		};

		self.Generation = Some(Generation);

		self.Task = Some(Runtime.spawn(async move {
			tokio::time::sleep(Delay).await;

			Wake(Generation);
		}));

		true
	}

	/// Aborts and forgets the armed task.
	pub fn Disarm(&mut self) -> bool {
		self.Generation = None;

		match self.Task.take() {
			Some(Task) => {
				Task.abort();

				true
			},

			None => false,
		}
	}

	/// Permanently disposes the timer and aborts its task.
	pub fn Dispose(&mut self) -> bool {
		self.Disposed = true;

		self.Disarm()
	}

	/// Whether a task is armed and has not finished.
	pub fn Is_Armed(&self) -> bool {
		self.Task.as_ref().is_some_and(|Task| !Task.is_finished())
	}

	/// Generation carried by the armed task, if any.
	pub fn Generation(&self) -> Option<u64> { self.Generation }

	/// Whether `Dispose` has closed this timer.
	pub fn Is_Disposed(&self) -> bool { self.Disposed }
}

impl Drop for Timer {
	fn drop(&mut self) { self.Disarm(); }
}
