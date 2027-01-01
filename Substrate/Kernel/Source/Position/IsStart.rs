//! # Kernel::Position::IsStart: whether this is the first position
//!
//! ## Contract
//!
//! - `Struct::Is_Start(self) -> bool`: true iff the stored index is 0.
//!
//! ## Limits
//!
//! - Reads the stored field only.

impl KernelPosition {

	/// Whether this is the first position.
	pub fn Is_Start(self) -> bool { self.0 == 0 }
}

use super::KernelPosition;
