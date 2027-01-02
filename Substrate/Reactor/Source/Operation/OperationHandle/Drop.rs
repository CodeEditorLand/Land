//! # Reactor::Operation::OperationHandle::Drop: cancel on abandoned handle
//!
//! ## Contract
//!
//! - Dropping an armed handle MUST cancel the shared `Hosted::Time::Scope::Scope`
//!   handle so the operation task settles `Cancelled` and reclaims its slot and
//!   permit.
//! - Dropping a disarmed handle (after `wait` or `detach`) MUST NOT signal.
//!
//! ## Limits
//!
//! - The signal is synchronous and non-blocking; the actual cleanup happens
//!   when the operation task is next polled.

impl<T, E> std::ops::Drop for super::OperationHandle<T, E> {
	fn drop(&mut self) {
		if self.armed {
			let _ = self.cancel.Cancel();
		}
	}
}
