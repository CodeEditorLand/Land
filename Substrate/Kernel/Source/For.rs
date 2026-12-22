//! # Kernel::For: a recursor bound to the fact it eliminates
//!
//! ## Contract
//!
//! - `For<Recursor, Fact>` pairs a recursor with the fact it eliminates;
//!   `Recursor` and `Fact` are public fields.
//! - `New(<Recursor>, <Fact>)` builds the pair unchanged.
//! - `Map(<Fn>)` applies `<Fn>` to `<Fact>` and MUST preserve `<Recursor>`.
//! - `Into_Parts()` returns `(<Recursor>, <Fact>)`.
//! - `Apply()` runs the recursor on the fact and MUST return exactly `<Recursor
//!   as Recursor<Fact>>::Apply(&Recursor, Fact)`.
//!
//! ## Limits
//!
//! - A reified application, not a dependent pair: the result type lives in
//!   `Recursor::Out`, and the recursor must implement `Recursor<Fact>`.
//! - No caching, digest or identity; a caller that needs a digest wraps the
//!   parts in `Carried` or the owning family.

/// A recursor bound to the fact it eliminates.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct For<Recursor, Fact> {

	/// The recursor that eliminates the fact.
	pub Recursor:Recursor,

	/// The fact the recursor is for.
	pub Fact:Fact,
}

impl<Recursor, Fact> For<Recursor, Fact> {

	/// Pair a recursor with the fact it eliminates.
	pub fn New(Recursor:Recursor, Fact:Fact) -> Self { Self { Recursor, Fact } }

	/// Transform the fact while keeping the recursor unchanged.
	pub fn Map<Out>(
		self,

		Change:impl FnOnce(Fact) -> Out,
	) -> For<Recursor, Out> {
		For { Fact:Change(self.Fact), Recursor:self.Recursor }
	}

	/// Return the recursor and the fact.
	pub fn Into_Parts(self) -> (Recursor, Fact) { (self.Recursor, self.Fact) }
}

impl<Recursor, Fact> For<Recursor, Fact>
where
	Recursor: crate::Recursor::Recursor<Fact>,

{

	/// Run the recursor on the fact.
	pub fn Apply(self) -> <Recursor as crate::Recursor::Recursor<Fact>>::Out {
		self.Recursor.Apply(self.Fact)
	}
}
