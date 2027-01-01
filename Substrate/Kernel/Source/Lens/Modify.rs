//! # Kernel::Lens::Modify: read then write the part
//!
//! ## Contract
//!
//! - `Struct::Modify(<Whole>, <Change>)`: sets the part to
//!   `Change(Get(<Whole>))`.
//!
//! ## Limits
//!
//! - Reads the part once and writes the changed value.

impl<Whole, Part> KernelLens<Whole, Part> {
	/// Replace the part with the result of `Change` applied to its current
	/// value.
	pub fn Modify(&self, Whole: &mut Whole, Change: impl FnOnce(Part) -> Part) {
		let Next = Change((self.Get)(Whole));

		(self.Set)(Whole, Next);
	}
}

use super::KernelLens;
