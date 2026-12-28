//! # Reactor::Operation::Operations::Try_Submit_With: admit a retryable operation without waiting
//!
//! ## Contract
//!
//! - `try_submit_with(factory, policy, timeout)` MUST behave like `submit_with`
//!   but MUST NOT wait for a permit: when every permit is taken it MUST
//!   increment `rejected` and return `SubmitError::Overloaded(factory)` with
//!   the factory unstarted.
//! - When the completion mailbox is closed it MUST return
//!   `SubmitError::Closed(factory)` with the factory unstarted.
//!
//! ## Limits
//!
//! - A refused factory never ran and left no slot, task or permit behind.
//! - Requires a Tokio runtime context on the success path.

use std::{future::Future, sync::atomic::Ordering, time::Duration};

use super::{
	super::{AttemptPolicy, OperationHandle, SubmitError},
	Admit_Impl,
	Operations,
};

impl<T, E> Operations<T, E>
where
	T: Clone + Send + 'static,

	E: Clone + Send + 'static,

{

	/// Admit an operation built by `factory` under `policy` if a permit is
	/// free, without waiting.
	pub fn try_submit_with<F, Fut, P>(
		&self,

		factory:F,

		policy:P,

		timeout:Option<Duration>,
	) -> Result<OperationHandle<T, E>, SubmitError<F>>
	where
		F: FnMut(u32) -> Fut + Send + 'static,

		Fut: Future<Output = Result<T, E>> + Send + 'static,

		P: AttemptPolicy<E>, {
		if self.inner.mailbox.is_closed() {
			return Err(SubmitError::Closed(factory));
		}

		let permit = match self.inner.permits.clone().try_acquire_owned() {
			Ok(permit) => permit,

			Err(_) => {
				self.inner.metrics.rejected.fetch_add(1, Ordering::Relaxed);

				return Err(SubmitError::Overloaded(factory));
			},
		};

		Ok(Admit_Impl::admit(&self.inner, permit, factory, policy, timeout))
	}
}
