//! # Hosted::Time::Cancellation: cloneable cooperative cancellation token
//!
//! ## Contract
//!
//! - `New()` / `Default`: an uncancelled token.
//! - `Cancel()`: permanently marks this token and every child cancelled;
//!   idempotent and safe to call from any thread.
//! - `Is_Cancelled()`: whether `Cancel` has been called on this token or an
//!   ancestor.
//! - `Cancelled()`: async wait that resolves immediately when already cancelled
//!   and otherwise on the first `Cancel`.
//! - `Child()`: a token cancelled when this token is cancelled, which can also
//!   be cancelled independently without affecting the parent.
//!
//! ## Limits
//!
//! - Cooperative only: cancellation never interrupts code that does not await
//!   `Cancelled()` or race a timer/operation against it.
//! - Native targets only (Tokio runtime dependency).

/// Cloneable cancellation token shared between an owner and its waits.
#[derive(Clone, Debug)]
pub struct Cancellation {
	/// Underlying Tokio cancellation token.
	Token:CancellationToken,
}

impl Cancellation {
	/// Creates an uncancelled token.
	pub fn New() -> Self { Self { Token:CancellationToken::new() } }

	/// Permanently cancels this token and its children.
	pub fn Cancel(&self) { self.Token.cancel(); }

	/// Whether this token or an ancestor has been cancelled.
	pub fn Is_Cancelled(&self) -> bool { self.Token.is_cancelled() }

	/// Waits until this token is cancelled.
	pub async fn Cancelled(&self) { self.Token.cancelled().await; }

	/// Creates a child token cancelled with this one.
	pub fn Child(&self) -> Self { Self { Token:self.Token.child_token() } }
}

impl Default for Cancellation {
	fn default() -> Self { Self::New() }
}

use tokio_util::sync::CancellationToken;
