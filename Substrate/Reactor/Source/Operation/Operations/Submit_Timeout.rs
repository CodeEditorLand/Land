//! # Reactor::Operation::Operations::Submit_Timeout: admit a future with a deadline
//!
//! ## Contract
//!
//! - `submit_timeout(future, timeout)` MUST behave like `submit`, additionally
//!   bounding the whole operation by one deadline of `timeout` from admission.
//! - A future that has not finished when the deadline elapses MUST settle as
//!   `Outcome::TimedOut` (caller error `OperationError::TimedOut`).
//!
//! ## Limits
//!
//! - One total deadline; there is no per-attempt timeout here.
//! - A zero timeout settles `TimedOut` without polling the future.
//! - A caller waiting for a permit does not observe mailbox closure until a
//!   permit is acquired; it then returns `SubmitError::Closed(future)` without
//!   starting the future.

use std::{future::Future, time::Duration};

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
	/// Admit `future` as an operation bounded by `timeout`.
	pub async fn submit_timeout<Fut>(
		&self,

		future: Fut,

		timeout: Duration,
	) -> Result<OperationHandle<T, E>, SubmitError<Fut>>
	where
		Fut: Future<Output = Result<T, E>> + Send + 'static, {
		if self.inner.mailbox.is_closed() {
			return Err(SubmitError::Closed(future));
		}

		let permit = match self.inner.permits.clone().acquire_owned().await {
			Ok(permit) => permit,

			Err(_) => return Err(SubmitError::Closed(future)),
		};

		if self.inner.mailbox.is_closed() {
			return Err(SubmitError::Closed(future));
		}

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
