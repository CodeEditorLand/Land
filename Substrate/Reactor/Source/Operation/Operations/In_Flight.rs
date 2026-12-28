//! # Reactor::Operation::Operations::In_Flight: count live operations
//!
//! ## Contract
//!
//! - `in_flight()` MUST return the number of live `Pending` entries in the
//!   runtime's registry.
//!
//! ## Limits
//!
//! - A snapshot of the registry length under its lock; tasks whose slot was
//!   claimed but that have not yet exited are no longer counted.

use super::{super::Lock_Impl, Operations};

impl<T, E> Operations<T, E> {

	/// Number of operations currently live in the registry.
	pub fn in_flight(&self) -> usize {
		Lock_Impl::lock(&self.inner.registry).len()
	}
}
