//! # Kernel::Position::Next: the next position
//!
//! ## Contract
//!
//! - `Struct::Next(self) -> Option<Struct>`: the next position, or `None` at
//!   `usize::MAX`.
//!
//! ## Limits
//!
//! - Checked addition.

impl KernelPosition {

	/// The next position, or `None` at `usize::MAX`.
	pub fn Next(self) -> Option<Self> { self.0.checked_add(1).map(Self) }
}

use super::KernelPosition;
