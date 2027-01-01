//! # Kernel::Recursor: one recursor's action on a fact
//!
//! ## Contract
//!
//! - `Recursor<Fact>` exposes `Apply(<Fact>) -> <Out>`; `Out` is the recursor's
//!   result type for that fact.
//! - `Apply` MUST be pure and total over the fact type the implementation
//!   accepts; a refusal is carried in `<Out>`, never a panic.
//! - Implementations MUST NOT mutate external state.
//!
//! ## Limits
//!
//! - One method only; no associated error, no recursion budget, no allocation.
//! - The dual direction (unfold) lives in `Coalgebra`; a reified application is
//!   `For<Recursor, Fact>`.

/// One recursor's action on a fact.
pub trait Recursor<Fact> {

	/// What the recursor produces for the fact.
	type Out;

	/// Eliminate the fact.
	fn Apply(&self, Fact: Fact) -> Self::Out;
}
