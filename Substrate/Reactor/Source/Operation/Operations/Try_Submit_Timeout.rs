//! # Reactor::Operation::Operations::Try_Submit_Timeout: admit a future with a deadline, without waiting
//!
//! ## Contract
//!
//! - `try_submit_timeout(future, timeout)` MUST behave like `try_submit`,
//!   additionally bounding the whole operation by one deadline of `timeout`
//!   from admission.
//! - Overload MUST increment `rejected` and return the future unstarted.
//!
//! ## Limits
//!
//! - One total deadline; a zero timeout settles `TimedOut` without polling.

use std::{future::Future, sync::atomic::Ordering, time::Duration};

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
	/// Admit `future` if a permit is free, bounded by `timeout`.
	pub fn try_submit_timeout<Fut>(
		&self,

		future: Fut,

		timeout: Duration,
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
			Some(timeout),
		))
	}
}

use Hosted::Execution::BestEffort::RetryPolicy::RetryPolicy;
