//! # Reactor::Job::CancelToken: cooperative cancellation signal for one job
//!
//! ## Contract
//!
//! - `new()` MUST return a fresh uncancelled token; clones share one flag.
//! - `is_cancelled()` MUST report whether the token has been cancelled.
//! - `cancel()` MUST set the shared flag; setting it twice is a no-op.
//! - `CancelGuard` MUST cancel its token when dropped, so dropping an admitted
//!   job future (cancellation, timeout, supersession or teardown) sets the flag
//!   the job factory received.
//!
//! ## Limits
//!
//! - The flag is a relaxed atomic bool: cancellation is cooperative and
//!   observed by polling `is_cancelled`; the token does not wake a blocked
//!   worker by itself.

use std::sync::{
	Arc,
	atomic::{AtomicBool, Ordering},
};

/// A cloneable cooperative cancellation flag passed to every admitted job.
#[derive(Clone, Debug)]
pub struct CancelToken {
	/// Shared cancellation flag.
	flag:Arc<AtomicBool>,
}

impl CancelToken {
	/// Create a fresh uncancelled token.
	pub fn new() -> Self { Self { flag:Arc::new(AtomicBool::new(false)) } }

	/// Whether cancellation has been signalled.
	pub fn is_cancelled(&self) -> bool { self.flag.load(Ordering::Relaxed) }

	/// Signal cancellation to every holder of this token.
	pub fn cancel(&self) { self.flag.store(true, Ordering::Relaxed); }
}

impl Default for CancelToken {
	fn default() -> Self { Self::new() }
}

/// Cancels a token when the admitted job future is dropped.
pub(super) struct CancelGuard {
	/// Token cancelled on drop.
	token:CancelToken,
}

impl CancelGuard {
	/// Arm a guard for `token`.
	pub(super) fn new(token:CancelToken) -> Self { Self { token } }
}

impl Drop for CancelGuard {
	fn drop(&mut self) { self.token.cancel(); }
}
