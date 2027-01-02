//! # Reactor::Operation::Cancelled: await a cancellation signal
//!
//! ## Contract
//!
//! - `cancelled(cancel)` MUST resolve once the shared `Hosted::Time::Scope::Scope`
//!   handle is cancelled (including its deadline expiry).
//! - It MUST be cancel-safe: dropping the returned future MUST NOT lose a later
//!   notification.
//!
//! ## Limits
//!
//! - One scope handle; cancellation is sticky and typed.

use Hosted::Time::Scope::Scope as Cancellation;

/// Resolve when the scope is cancelled.
pub(super) async fn cancelled(cancel: &Cancellation) {
	cancel.Cancelled().await;
}
