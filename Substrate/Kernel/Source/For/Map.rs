//! # Kernel::For::Map: transform the fact
//!
//! ## Contract
//!
//! - `Struct::Map(<Change>) -> Struct<Recursor, Out>`: applies `<Change>` to
//!   `<Fact>` and MUST preserve `<Recursor>`.
//!
//! ## Limits
//!
//! - Keeps the recursor unchanged.

impl<Recursor, Fact> Struct<Recursor, Fact> {

	/// Transform the fact while keeping the recursor unchanged.
	pub fn Map<Out>(
		self,

		Change:impl FnOnce(Fact) -> Out,
	) -> Struct<Recursor, Out> {
		Struct { Fact:Change(self.Fact), Recursor:self.Recursor }
	}
}

use super::Struct;
