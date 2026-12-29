//! # Hosted::Remap::CommutativeCombine: a commutativity promise
//!
//! ## Contract
//!
//! - Implementing this marker promises `Combine(a, b) == Combine(b, a)` for
//!   every value in the domain.
//! - The promise is semantic, not compiler-proved; tests pin it.
//!
//! ## Limits
//!
//! - Commutativity alone does not allow tree folds; use `AssociativeCombine`
//!   for that.

/// A combine that is commutative.
pub trait CommutativeCombine: Combine {}

use super::Combine::Combine;
