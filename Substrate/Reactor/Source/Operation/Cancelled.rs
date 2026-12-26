//! # Reactor::Operation::Cancelled: await a cancellation signal
//!
//! ## Contract
//!
//! - `cancelled(receiver)` MUST resolve once the watched value is `true` or the
//!   signal channel closes.
//! - It MUST be cancel-safe: dropping the returned future MUST NOT lose a later
//!   notification.
//!
//! ## Limits
//!
//! - One watch receiver; the signal is sticky (`true` stays `true`).

use tokio::sync::watch;

/// Resolve when cancellation is signalled or the signal channel closes.
pub(super) async fn cancelled(receiver:&mut watch::Receiver<bool>) {

	if *receiver.borrow() {
		return;
	}

	loop {
		if receiver.changed().await.is_err() {
			return;
		}

		if *receiver.borrow() {
			return;
		}
	}
}
