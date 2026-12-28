//! # Reactor::Operation::Operations::Submit_With: admit a retryable operation, waiting for a permit
//!
//! ## Contract
//!
//! - `submit_with(factory, policy, timeout)` MUST wait for an in-flight permit,
//!   then call `factory(attempt)` (1-based attempt number) for each attempt the
//!   policy allows.
//! - A failed attempt MUST be retried only while attempts remain and
//!   `policy.should_retry(&error)` is true;
//!   `policy.backoff_for_attempt(attempt)` is slept after each failed attempt,
//!   and the optional `timeout` bounds the whole sequence.
//! - Exhausted retries MUST settle `Degraded(error)` when the policy is
//!   best-effort, otherwise `Failed(error)`.
//! - On overload or closed mailbox the factory MUST be returned unstarted.
//!
//! ## Limits
//!
//! - Waiting is done by the calling task; no future or task is buffered inside
//!   the runtime before admission.
//! - A caller waiting for a permit does not observe mailbox closure until a
//!   permit is acquired; it then returns `SubmitError::Closed(factory)` without
//!   starting the factory.
//! - Requires a Tokio runtime context on the success path.

use std::{future::Future, time::Duration};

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

	/// Admit an operation built by `factory` under `policy`, waiting for a
	/// permit.
	pub async fn submit_with<F, Fut, P>(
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

		let permit = match self.inner.permits.clone().acquire_owned().await {
			Ok(permit) => permit,

			Err(_) => return Err(SubmitError::Closed(factory)),
		};

		if self.inner.mailbox.is_closed() {
			return Err(SubmitError::Closed(factory));
		}

		Ok(Admit_Impl::admit(&self.inner, permit, factory, policy, timeout))
	}
}
