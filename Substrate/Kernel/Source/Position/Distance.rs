//! # Kernel::Position::Distance: forward distance
//!
//! ## Contract
//!
//! - `Struct::Distance(<Other>) -> Option<usize>`: the distance from this
//!   position to `Other`, when `Other >= Self`.
//!
//! ## Limits
//!
//! - Forward only; `None` when `Other < Self`.

impl KernelPosition {

	/// The distance from this position to `Other`, when `Other >= Self`.
	pub fn Distance(self, Other:Self) -> Option<usize> {
		Other.0.checked_sub(self.0)
	}
}

use super::KernelPosition;
