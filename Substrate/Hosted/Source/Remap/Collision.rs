//! # Hosted::Remap::Collision: two sources reached one destination
//!
//! ## Contract
//!
//! - `Destination` is the shared target key.
//! - `FirstSource` and `SecondSource` are the two sources in deterministic
//!   `(destination, source)` order.
//!
//! ## Limits
//!
//! - Carries exactly two witnesses; a full collision group is the enclosing
//!   mechanism's responsibility.

/// A two-source collision witness.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct Collision<K1, K2> {
	/// The shared destination key.
	pub Destination: K2,

	/// The first source in sorted order.
	pub FirstSource: K1,

	/// The second source in sorted order.
	pub SecondSource: K1,
}

impl<K1, K2> Collision<K1, K2> {
	/// Builds one collision witness.
	pub fn New(Destination: K2, FirstSource: K1, SecondSource: K1) -> Self {
		Self { Destination, FirstSource, SecondSource }
	}
}
