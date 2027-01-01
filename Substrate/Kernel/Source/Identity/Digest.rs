//! # Kernel::Identity::Digest: a stable lowercase hex digest
//!
//! ## Contract
//!
//! - `IdentityDigest`: a stable lowercase hex digest.
//!
//! ## Limits
//!
//! - A type alias for `String`; no validation.

/// A stable lowercase hex digest.
pub type IdentityDigest = String;
