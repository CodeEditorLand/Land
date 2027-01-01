//! # Identity::Profile::Encoding::Portable: the portable integer bound
//!
//! ## Contract
//!
//! - `Const`: the largest integer the contract calls portable.
//!
//! ## Limits
//!
//! - A single constant (`2^53 - 1`).

/// The largest integer the contract calls portable.
pub(super) const Const: i64 = 9007199254740991;
