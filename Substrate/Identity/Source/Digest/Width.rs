//! # Identity::Digest::Width: the width of a digest
//!
//! ## Contract
//!
//! - `Const`: the number of lowercase hexadecimal characters a SHA-256 digest
//!   has.
//!
//! ## Limits
//!
//! - Private to `Digest`; used by `Parse` alone.

/// The number of lowercase hexadecimal characters a SHA-256 digest has.
pub(super) const Const: usize = 64;
