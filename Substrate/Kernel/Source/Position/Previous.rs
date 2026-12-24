//! # Kernel::Position::Previous: the previous position
//!
//! ## Contract
//!
//! - `Struct::Previous(self) -> Option<Struct>`: the previous position, or
//!   `None` at zero.
//!
//! ## Limits
//!
//! - Checked subtraction.

use super::Struct;

impl Struct {
	/// The previous position, or `None` at zero.
	pub fn Previous(self) -> Option<Self> { self.0.checked_sub(1).map(Self) }
}
