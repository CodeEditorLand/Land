//! # Reactor::Operation::Operations::Submit: admit a future, waiting for a permit
//!
//! ## Contract
//!
//! - `submit(future)` MUST wait for an in-flight permit when the bound is
//!   reached, then register and spawn `future`.
//! - When the completion mailbox is closed it MUST return
//!   `SubmitError::Closed(future)` with the future unstarted.
//! - The returned handle MUST carry the operation's fresh `RequestKey`.
//!
//! ## Limits
//!
//! - Waiting is done by the calling task; the runtime buffers no future and no
//!   task until a permit is acquired.
//! - A caller waiting for a permit does not observe mailbox closure until a
//!   permit is acquired; it then returns `SubmitError::Closed(future)` without
//!   starting the future.
//! - Requires a Tokio runtime context; panics otherwise.

use std::future::Future;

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
	/// Admit `future` as an operation, waiting for an in-flight permit.
	pub async fn submit<Fut>(
		&self,

		future: Fut,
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
			None,
		))
	}
}

use Hosted::Execution::BestEffort::RetryPolicy::RetryPolicy;
