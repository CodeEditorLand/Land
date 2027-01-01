//! # Kernel::For: a recursor bound to the fact it eliminates
//!
//! ## Contract
//!
//! - `Struct<Recursor, Fact>` pairs a recursor with the fact it eliminates;
//!   `Recursor` and `Fact` are public fields.
//! - `New::Fn(<Recursor>, <Fact>)` builds the pair unchanged.
//! - `Map::Fn(<Fn>)` applies `<Fn>` to `<Fact>` and MUST preserve `<Recursor>`.
//! - `IntoParts::Fn()` returns `(<Recursor>, <Fact>)`.
//! - `Apply::Fn()` runs the recursor on the fact and MUST return exactly
//!   `<Recursor as Recursor<Fact>>::Apply(&Recursor, Fact)`.
//!
//! ## Limits
//!
//! - A reified application, not a dependent pair: the result type lives in
//!   `Recursor::Out`, and the recursor must implement `Recursor<Fact>`.
//! - No caching, digest or identity; a caller that needs a digest wraps the
//!   parts in `Carried` or the owning family.
//!
//! Schema index: this file holds `For::KernelFor` and declares its children.

pub mod Apply;

pub mod IntoParts;

pub mod Map;

pub mod New;

/// A recursor bound to the fact it eliminates.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct KernelFor<Recursor, Fact> {

	/// The recursor that eliminates the fact.
	pub Recursor: Recursor,

	/// The fact the recursor is for.
	pub Fact: Fact,
}
