//! # Kernel::Carried::IntoParts: return both parts
//!
//! ## Contract
//!
//! - `Struct::Into_Parts() -> (<Identity>, <Item>)`: returns the identity and
//!   the carried item.
//!
//! ## Limits
//!
//! - Consumes the pair.

impl<Identity, Item> KernelCarried<Identity, Item> {

	/// Return the identity and the carried item.
	pub fn Into_Parts(self) -> (Identity, Item) { (self.Identity, self.Item) }
}

use super::KernelCarried;
