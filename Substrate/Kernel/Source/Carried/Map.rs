//! # Kernel::Carried::Map: transform the carried item
//!
//! ## Contract
//!
//! - `Struct::Map(<Fn>) -> Struct<Identity, Out>`: applies `<Fn>` to `<Item>`
//!   and MUST preserve `<Identity>` unchanged.
//!
//! ## Limits
//!
//! - Use for a projection that does not change identity.

impl<Identity, Item> KernelCarried<Identity, Item> {
	/// Transform the carried item while keeping the identity unchanged.
	pub fn Map<Out>(
		self,

		Fn: impl FnOnce(Item) -> Out,
	) -> KernelCarried<Identity, Out> {
		KernelCarried { Identity: self.Identity, Item: Fn(self.Item) }
	}
}

use super::KernelCarried;
