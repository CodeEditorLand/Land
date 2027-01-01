//! # Kernel::Lens::New: build a lens
//!
//! ## Contract
//!
//! - `Struct::New(<Get>, <Set>) -> Struct`: builds a lens from its getter and
//!   setter, keeping both unchanged.
//!
//! ## Limits
//!
//! - Keeps the function pointers as given.

impl<Whole, Part> KernelLens<Whole, Part> {
	/// Build a lens from its getter and setter.
	pub fn New(Get: fn(&Whole) -> Part, Set: fn(&mut Whole, Part)) -> Self {
		Self { Get, Set }
	}
}

use super::KernelLens;
