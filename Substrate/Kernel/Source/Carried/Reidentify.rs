//! # Kernel::Carried::Reidentify: replace the identity
//!
//! ## Contract
//!
//! - `Struct::Reidentify(<Identity_Of>) -> Struct`: replaces `<Identity>` with
//!   `<Identity_Of>(<Item>)` after the item changed.
//!
//! ## Limits
//!
//! - Keeps the item unchanged.

impl<Identity, Item> KernelCarried<Identity, Item> {
	/// Replace the identity with `Identity_Of(<Item>)` after the item changed.
	pub fn Reidentify(
		self,

		Identity_Of: impl FnOnce(&Item) -> Identity,
	) -> Self {
		let Identity = Identity_Of(&self.Item);

		Self { Identity, Item: self.Item }
	}
}

use super::KernelCarried;
