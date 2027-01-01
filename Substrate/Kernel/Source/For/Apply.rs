//! # Kernel::For::Apply: run the recursor on the fact
//!
//! ## Contract
//!
//! - `Struct::Apply() -> <Recursor as Recursor<Fact>>::Out`: runs the recursor
//!   on the fact and MUST return exactly `<Recursor as
//!   Recursor<Fact>>::Apply(&Recursor, Fact)`.
//!
//! ## Limits
//!
//! - Requires `Recursor: Recursor<Fact>`.

impl<Recursor, Fact> KernelFor<Recursor, Fact>
where
	Recursor: crate::Recursor::Recursor<Fact>,

{

	/// Run the recursor on the fact.
	pub fn Apply(self) -> <Recursor as crate::Recursor::Recursor<Fact>>::Out {
		self.Recursor.Apply(self.Fact)
	}
}

use super::KernelFor;
