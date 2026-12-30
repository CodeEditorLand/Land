//! # Reactor::Operation::OperationHandle::Key: the operation's RequestKey
//!
//! ## Contract
//!
//! - `key()` MUST return the generational key assigned at admission.
//!
//! ## Limits
//!
//! - The key stays valid for cancellation and completion only while the
//!   operation is live; afterwards it is stale.

impl<T, E> super::OperationHandle<T, E> {

	/// The generational key of this operation.
	pub fn key(&self) -> crate::RequestKey { self.key }
}
