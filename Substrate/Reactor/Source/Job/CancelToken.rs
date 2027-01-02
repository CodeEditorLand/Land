//! # Reactor::Job::CancelToken: cooperative cancellation view over Hosted::Time::Scope::Scope
//!
//! ## Contract
//!
//! - `new()` MUST return a fresh uncancelled token; clones share one scope.
//! - `is_cancelled()` MUST report whether the token's scope has been cancelled
//!   (including a deadline expiry or an ancestor cancellation).
//! - `cancel()` MUST cancel the shared scope with `Cancel_Reason::Requested`;
//!   cancelling twice is a no-op.
//! - `reason()` MUST report the typed `Hosted::Time::Scope::Reason` once the
//!   token is cancelled (`Requested`, `Superseded`, `Shutdown`, `Deadline`,
//!   ...).
//! - `CancelGuard` MUST cancel its token when dropped, so dropping an admitted
//!   job future (cancellation, timeout, supersession or teardown) sets the flag
//!   the job factory received.
//!
//! ## Limits
//!
//! - This is a compatibility view over the single `Hosted::Time::Scope::Scope` owner:
//!   it holds no flag, counter or reason of its own. Cancellation is
//!   cooperative and observed by polling `is_cancelled`, awaiting `wait()`, or
//!   registering a cleanup guard; the token does not wake a blocked worker by
//!   itself unless the job awaits the scope.
//!
//! Because: `CancelToken` used to own a private `Arc<AtomicBool>` beside the
//! Hosted cancellation token, so a job could not carry a reason, deadline or
//! child scope; delegating keeps the job API while one owner owns the state.

use Hosted::Time::{Scope::Reason as Cancel_Reason, Scope::Scope};

/// A cloneable cooperative cancellation view passed to every admitted job.
#[derive(Clone, Debug)]
pub struct CancelToken {
	/// Single cancellation/disposal scope owner.
	Scope: Scope,
}

impl CancelToken {
	/// Create a fresh uncancelled token.
	pub fn new() -> Self { Self { Scope: Scope::New() } }

	/// Whether cancellation has been signalled.
	pub fn is_cancelled(&self) -> bool { self.Scope.Is_Cancelled() }

	/// Signal cancellation to every holder of this token.
	pub fn cancel(&self) { let _ = self.Scope.Cancel(); }

	/// Signal cancellation with a typed reason; first reason wins.
	pub fn cancel_with(&self, Reason: Cancel_Reason) {
		let _ = self.Scope.Cancel_With(Reason);
	}

	/// Typed reason once cancelled, or `None` while live.
	pub fn reason(&self) -> Option<Cancel_Reason> { self.Scope.Reason() }

	/// The underlying scope, for cleanup guards and child scopes.
	pub fn scope(&self) -> Scope { self.Scope.clone() }

	/// Waits until cancellation and returns the typed reason.
	pub async fn wait(&self) -> Cancel_Reason { self.Scope.Wait().await }
}

impl Default for CancelToken {
	fn default() -> Self { Self::new() }
}

/// Cancels a token when the admitted job future is dropped.
pub(super) struct CancelGuard {
	/// Token cancelled on drop.
	token: CancelToken,
}

impl CancelGuard {
	/// Arm a guard for `token`.
	pub(super) fn new(token: CancelToken) -> Self { Self { token } }
}

impl Drop for CancelGuard {
	fn drop(&mut self) { self.token.cancel(); }
}

#[cfg(test)]
mod Test {
	use Hosted::Time::Scope::Reason as Cancel_Reason;

	use super::CancelToken;

	/// First-reason ownership and idempotent cancellation: once a reason is
	/// recorded every later cancel keeps it and cancellation is monotone.
	#[test]
	fn Preserve_First_Cancel_Reason_And_Cancel_Idempotently() {
		let Token = CancelToken::new();

		assert!(!Token.is_cancelled());

		assert!(Token.reason().is_none());

		Token.cancel_with(Cancel_Reason::Superseded);

		assert!(Token.is_cancelled());

		assert_eq!(Token.reason(), Some(Cancel_Reason::Superseded));

		Token.cancel();

		Token.cancel_with(Cancel_Reason::Shutdown);

		assert_eq!(Token.reason(), Some(Cancel_Reason::Superseded));
	}
}
