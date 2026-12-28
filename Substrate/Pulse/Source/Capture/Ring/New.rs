//! # Pulse::Capture::Ring::New: build a bounded ring
//!
//! ## Contract
//!
//! - `New(<Capacity>) -> Self` MUST build a ring with a fixed capacity (at
//!   least one).
//!
//! ## Limits
//!
//! - A zero capacity is raised to one.

impl super::Struct {

	/// Build a ring with a fixed capacity (at least one).
	pub fn New(Capacity:usize) -> Self {
		let Capacity = Capacity.max(1);

		Self {
			Capacity,

			Dropped:0,

			Entries:std::collections::VecDeque::with_capacity(Capacity),
		}
	}
}
