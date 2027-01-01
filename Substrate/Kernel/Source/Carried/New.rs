//! # Kernel::Carried::New: pair an identity with an item
//!
//! ## Contract
//!
//! - `Struct::New(<Identity>, <Item>) -> Struct`: pairs an identity with an
//!   item.
//!
//! ## Limits
//!
//! - Keeps both values unchanged.

impl<Identity, Item> KernelCarried<Identity, Item> {
	/// Pair an identity with an item.
	pub fn New(Identity: Identity, Item: Item) -> Self {
		Self { Identity, Item }
	}
}

use super::KernelCarried;
