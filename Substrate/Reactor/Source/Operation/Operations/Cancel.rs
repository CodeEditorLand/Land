//! # Reactor::Operation::Operations::Cancel: cancel one operation by key
//!
//! ## Contract
//!
//! - `cancel(key)` MUST settle a live operation as `Outcome::Cancelled`: remove
//!   its slot, fire its cancellation signal, reply `OperationError::Cancelled`
//!   to a waiting caller, count `cancelled` and route a `Cancelled` completion
//!   to the proactor; it MUST return `true`.
//! - For a stale key it MUST return `false` and MUST NOT reply, route, count a
//!   stale result or affect a newer occupant of the same slab slot.
//!
//! ## Limits
//!
//! - Awaits completion-mailbox capacity when the mailbox is full; the reply and
//!   slot removal have already happened by then.
//! - Cancellation is cooperative: the task observes the signal at its next
//!   await point and then exits.

use super::{
	super::{CompletionStatus, Outcome, Settle_Impl},
	Operations,
};

use crate::RequestKey;

impl<T, E> Operations<T, E>
where
	T: Clone + Send + 'static,

	E: Clone + Send + 'static,

{

	/// Cancel the live operation addressed by `key`; returns whether it was
	/// still live.
	pub async fn cancel(&self, key:RequestKey) -> bool {
		matches!(
			Settle_Impl::settle(&self.inner, key, Outcome::Cancelled).await,

			CompletionStatus::Delivered
		)
	}
}
