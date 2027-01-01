//! # Hosted::Remap::Combine: binary value combination
//!
//! ## Contract
//!
//! - `Combine` folds two values into one; the operation is pure.
//! - Parallel or tree folds require `AssociativeCombine`; unordered merges
//!   additionally require `CommutativeCombine`.
//!
//! ## Limits
//!
//! - The trait carries no identity element; empty folds return `None`.

/// A binary value combination.
pub trait Combine {
	/// The value type being combined.
	type Value;

	/// Combines two values.
	fn Combine(&self, Left: Self::Value, Right: Self::Value) -> Self::Value;
}
