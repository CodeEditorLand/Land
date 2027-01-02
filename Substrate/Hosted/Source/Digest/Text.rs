//! # Hosted::Digest::Text: SHA-256 digest of UTF-8 text
//!
//! ## Contract
//!
//! - `Fn(<Text>) -> String`: returns the lowercase SHA-256 hex digest of the
//!   UTF-8 text's bytes.
//! - `MUST` return the same text as `Hosted::Digest::Bytes::Fn` over
//!   `Text.as_bytes()`.
//!
//! ## Limits
//!
//! - Hashing uses `sha2`; the digest is not keyed or salted.

/// Lowercase SHA-256 hex digest of `Text`.
pub fn Fn(Text: &str) -> String { super::Bytes::Fn(Text.as_bytes()) }
