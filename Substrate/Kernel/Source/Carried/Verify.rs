//! # Kernel::Carried::Verify: check the carried identity
//!
//! ## Contract
//!
//! - `Struct::Verify(<Identity_Of>) -> bool`: whether the identity matches
//!   `Identity_Of(<Item>)`; a stale identity is refused as `false`.
//!
//! ## Limits
//!
//! - Uses `PartialEq` on the identity only.

impl<Identity: PartialEq, Item> KernelCarried<Identity, Item> {
	/// Whether the identity matches `Identity_Of(<Item>)`; a stale identity is
	/// refused as `false`.
	pub fn Verify(&self, Identity_Of: impl Fn(&Item) -> Identity) -> bool {
		Identity_Of(&self.Item) == self.Identity
	}
}

use super::KernelCarried;
