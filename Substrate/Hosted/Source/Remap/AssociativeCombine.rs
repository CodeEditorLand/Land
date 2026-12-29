//! # Hosted::Remap::AssociativeCombine: an associativity promise
//!
//! ## Contract
//!
//! - Implementing this marker promises `Combine(Combine(a, b), c) == Combine(a,
//!   Combine(b, c))` for every value in the domain.
//! - The promise is semantic, not compiler-proved; tests pin it.
//!
//! ## Limits
//!
//! - Associativity alone does not allow unordered merges; use
//!   `CommutativeCombine` for that.

/// A combine that is associative.
pub trait AssociativeCombine: Combine {}

use super::Combine::Combine;
