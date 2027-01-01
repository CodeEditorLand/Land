//! # Kernel::Identity::Verify: check a digest against text
//!
//! ## Contract
//!
//! - `Fn(<Text>, <Digest>) -> bool`: true iff `Digest_Of(<Text>) == <Digest>`.
//!
//! ## Limits
//!
//! - Compares hex text; no constant-time comparison.

/// Whether a digest matches the SHA-256 of the given text.
pub fn Fn(Text: &str, Digest: &str) -> bool {
	super::DigestOf::Fn(Text) == Digest
}
