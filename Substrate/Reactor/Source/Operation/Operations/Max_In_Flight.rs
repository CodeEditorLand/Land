//! # Reactor::Operation::Operations::Max_In_Flight: report the in-flight bound
//!
//! ## Contract
//!
//! - `max_in_flight()` MUST return the configured in-flight bound clamped to
//!   `1..=Semaphore::MAX_PERMITS`.
//!
//! ## Limits
//!
//! - Fixed at construction after clamping; the bound never grows.

use super::Operations;

impl<T, E> Operations<T, E> {

	/// The configured maximum number of in-flight operations.
	pub fn max_in_flight(&self) -> usize { self.inner.max_in_flight }
}
