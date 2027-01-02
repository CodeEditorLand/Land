//! # Reactor::Operation::Operations::Try_Submit: admit a future without waiting
//!
//! ## Contract
//!
//! - `try_submit(future)` MUST NOT wait: when every in-flight permit is taken
//!   it MUST increment `rejected` and return `SubmitError::Overloaded(future)`
//!   with the future unstarted.
//! - When the completion mailbox is closed it MUST return
//!   `SubmitError::Closed(future)` with the future unstarted.
//! - On success it MUST register and spawn `future` and return its handle.
//!
//! ## Limits
//!
//! - A refused future never ran and left no slot, task or permit behind.
//! - Requires a Tokio runtime context on the success path; panics otherwise.

use std::{future::Future, sync::atomic::Ordering};

use super::{
	super::{OperationHandle, SubmitError},
	Admit_Impl,
	Operations,
};

impl<T, E> Operations<T, E>
where
	T: Clone + Send + 'static,
	E: Clone + Send + 'static,
{
	/// Admit `future` if an in-flight permit is free, without waiting.
	pub fn try_submit<Fut>(
		&self,

		future: Fut,
	) -> Result<OperationHandle<T, E>, SubmitError<Fut>>
	where
		Fut: Future<Output = Result<T, E>> + Send + 'static, {
		if self.inner.mailbox.is_closed() {
			return Err(SubmitError::Closed(future));
		}

		let permit = match self.inner.permits.clone().try_acquire_owned() {
			Ok(permit) => permit,

			Err(_) => {
				self.inner.metrics.rejected.fetch_add(1, Ordering::Relaxed);

				return Err(SubmitError::Overloaded(future));
			},
		};

		let mut slot = Some(future);

		Ok(Admit_Impl::admit(
			&self.inner,
			permit,
			move |_attempt: u32| {
				slot.take().expect("a single-attempt operation is polled once")
			},
			RetryPolicy::none(),
			None,
		))
	}
}

use Hosted::Execution::BestEffort::RetryPolicy::RetryPolicy;
