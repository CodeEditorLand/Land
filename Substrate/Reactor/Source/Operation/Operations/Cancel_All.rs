//! # Reactor::Operation::Operations::Cancel_All: cancel every live operation
//!
//! ## Contract
//!
//! - `cancel_all()` MUST claim every live operation in one registry lock,
//!   decrement `active` for all of them, then settle each as
//!   `Outcome::Cancelled` (reply, count, route a completion) and return how
//!   many were cancelled.
//! - Operations admitted after the claim MUST NOT be cancelled by this call.
//!
//! ## Limits
//!
//! - Awaits completion-mailbox capacity for each cancelled completion.
//! - Each cancelled task exits at its next await point; permits are released
//!   when those tasks return.

use std::sync::atomic::Ordering;

use super::{
	super::{Lock_Impl, Outcome, Settle_Impl},
	Operations,
};

impl<T, E> Operations<T, E>
where
	T: Clone + Send + 'static,

	E: Clone + Send + 'static,

{

	/// Cancel every operation that is live at the moment of the call.
	pub async fn cancel_all(&self) -> usize {
		let drained = {
			let mut registry = Lock_Impl::lock(&self.inner.registry);

			let drained = registry.drain();

			if !drained.is_empty() {
				self.inner
					.metrics
					.active
					.fetch_sub(drained.len() as u64, Ordering::Relaxed);
			}

			drained
		};

		let count = drained.len();

		for (key, pending) in drained {
			Settle_Impl::deliver(&self.inner, key, pending, Outcome::Cancelled)
				.await;
		}

		count
	}
}
