//! # Kernel::Lens::Get: read the part
//!
//! ## Contract
//!
//! - `Struct::Get(<Whole>) -> Part`: reads the part without mutating the
//!   whole.
//!
//! ## Limits
//!
//! - Calls the stored getter only.

impl<Whole, Part> Struct<Whole, Part> {
	/// Read the part without mutating the whole.
	pub fn Get(&self, Whole:&Whole) -> Part { (self.Get)(Whole) }
}

use super::Struct;
