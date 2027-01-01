//! # Kernel::Lens::Set: write the part
//!
//! ## Contract
//!
//! - `Struct::Set(<Whole>, <Part>)`: writes the part into the whole.
//!
//! ## Limits
//!
//! - Calls the stored setter only.

impl<Whole, Part> KernelLens<Whole, Part> {
	/// Write the part into the whole.
	pub fn Set(&self, Whole: &mut Whole, Part: Part) { (self.Set)(Whole, Part) }
}

use super::KernelLens;
