//! # Reactor::Operation::OperationHandle::Wait: await the caller's result
//!
//! ## Contract
//!
//! - `wait()` MUST await the reply once and return it: `Ok(value)` for
//!   `Completed`, `Err(Failed/Degraded/Cancelled/TimedOut)` for the matching
//!   outcome, or `Err(OperationError::Lost)` when the reply channel closes
//!   without an outcome.
//! - It MUST disarm the handle before returning so the final drop does not
//!   signal cancellation.
//!
//! ## Limits
//!
//! - Consumes the handle. Dropping the `wait` future before it resolves drops
//!   the armed handle, which cancels the operation.

impl<T, E> super::OperationHandle<T, E> {

	/// Await the operation's single reply.
	pub async fn wait(mut self) -> Result<T, super::super::OperationError<E>> {
		let received = (&mut self.receiver).await;

		self.armed = false;

		match received {
			Ok(result) => result,

			Err(_) => Err(super::super::OperationError::Lost),
		}
	}
}
