//! # Reactor::Ring::Dropped: count evicted values
//!
//! ## Contract
//!
//! - `dropped() -> u64` MUST return the cumulative number of values evicted or
//!   refused for lack of capacity.
//!
//! ## Limits
//!
//! - Cumulative across the ring's lifetime; `clear` does not reset it.

impl<T> super::Ring<T> {

	/// Return the cumulative number of dropped values.
	pub fn dropped(&self) -> u64 { self.dropped }
}
