//! # Hosted::Process::Cancellation: cloneable cooperative cancellation token
//!
//! ## Contract
//!
//! - `New() -> Cancellation`: an uncancelled token; `Default` is the same.
//! - `Cancel(&self) -> bool`: requests cancellation; returns `true` only for
//!   the call that transitioned the token from uncancelled to cancelled.
//! - `Is_Cancelled(&self) -> bool`: whether cancellation has been requested.
//! - `Wait(&self)`: resolves once cancellation has been requested and returns
//!   immediately when it already has.
//! - Clones share one token: cancelling any clone cancels all of them.
//! - Reuses `tokio_util::sync::CancellationToken` for the wake/wait state; this
//!   wrapper adds only the atomic transition flag that makes `Cancel` report
//!   whether this call was the first to cancel.
//!
//! ## Limits
//!
//! - Cooperative only: the token never stops anything by itself; the process
//!   runner selects on `Wait` and performs the tree kill.
//! - Cancellation is permanent for one token; create a new token for a new
//!   operation.

use std::sync::{
	Arc,
	atomic::{AtomicBool, Ordering},
};

use tokio_util::sync::CancellationToken;

/// Cloneable cooperative cancellation token.
#[derive(Clone)]
pub struct Cancellation {
	/// Upstream cancellation state and wake machinery.
	Token:CancellationToken,

	/// Set once by the first `Cancel`, so `Cancel` can report the transition.
	Transitioned:Arc<AtomicBool>,
}

impl Cancellation {
	/// Creates an uncancelled token.
	pub fn New() -> Self {
		Self {
			Token:CancellationToken::new(),

			Transitioned:Arc::new(AtomicBool::new(false)),
		}
	}

	/// Requests cancellation; `true` only for the transitioning call.
	pub fn Cancel(&self) -> bool {
		let First = !self.Transitioned.swap(true, Ordering::SeqCst);

		if First {
			self.Token.cancel();
		}

		First
	}

	/// Whether cancellation has been requested.
	pub fn Is_Cancelled(&self) -> bool { self.Token.is_cancelled() }

	/// Resolves once cancellation has been requested.
	pub async fn Wait(&self) { self.Token.cancelled().await; }
}

impl Default for Cancellation {
	fn default() -> Self { Self::New() }
}

impl std::fmt::Debug for Cancellation {
	fn fmt(&self, Formatter:&mut std::fmt::Formatter<'_>) -> std::fmt::Result {
		Formatter
			.debug_struct("Cancellation")
			.field("Cancelled", &self.Is_Cancelled())
			.finish()
	}
}
