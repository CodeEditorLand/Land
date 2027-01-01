//! # Kernel::For::New: pair a recursor with its fact
//!
//! ## Contract
//!
//! - `Struct::New(<Recursor>, <Fact>) -> Struct`: builds the pair unchanged.
//!
//! ## Limits
//!
//! - Keeps both values unchanged.

impl<Recursor, Fact> KernelFor<Recursor, Fact> {
	/// Pair a recursor with the fact it eliminates.
	pub fn New(Recursor: Recursor, Fact: Fact) -> Self {
		Self { Recursor, Fact }
	}
}

use super::KernelFor;
