//! # Kernel::For::IntoParts: return both parts
//!
//! ## Contract
//!
//! - `Struct::Into_Parts() -> (<Recursor>, <Fact>)`: returns the recursor and
//!   the fact.
//!
//! ## Limits
//!
//! - Consumes the pair.

impl<Recursor, Fact> Struct<Recursor, Fact> {

	/// Return the recursor and the fact.
	pub fn Into_Parts(self) -> (Recursor, Fact) { (self.Recursor, self.Fact) }
}

use super::Struct;
