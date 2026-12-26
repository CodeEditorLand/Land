//! # Reactor::Operation::OperationHandle::Detach: let an operation finish unobserved
//!
//! ## Contract
//!
//! - `detach()` MUST consume the handle, disarm it and drop the reply receiver
//!   without signalling cancellation.
//!
//! ## Limits
//!
//! - The detached operation still holds its slot and permit until it settles;
//!   its completion still reaches the proactor, and the dropped reply is
//!   ignored by the runtime.

impl<T, E> super::OperationHandle<T, E> {

	/// Drop the reply receiver and let the operation finish without a caller.
	pub fn detach(mut self) { self.armed = false; }
}
