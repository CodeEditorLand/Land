//! # Kernel::Position::Offset: move by a signed delta
//!
//! ## Contract
//!
//! - `Struct::Offset(<Delta>) -> Option<Struct>`: moves by a signed delta,
//!   returning `None` when the result is out of range.
//!
//! ## Limits
//!
//! - Checked bounds; no sequence length.

impl KernelPosition {
	/// Move by a signed delta, returning `None` when the result is out of
	/// range.
	pub fn Offset(self, Delta: isize) -> Option<Self> {
		if Delta >= 0 {
			self.0.checked_add(Delta as usize).map(Self)
		} else {
			self.0.checked_sub(Delta.unsigned_abs()).map(Self)
		}
	}
}

use super::KernelPosition;
