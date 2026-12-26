//! # Kernel::Identity::DigestOf: SHA-256 of text
//!
//! ## Contract
//!
//! - `Fn(<Text>) -> Digest::Type`: SHA-256 of UTF-8 text as lowercase hex, 64
//!   chars.
//!
//! ## Limits
//!
//! - Hashes the text as given; callers call `Canonical::Fn` first where
//!   whitespace matters.

/// SHA-256 of UTF-8 text as lowercase hex.
pub fn Fn(Text:&str) -> super::Digest::Type {

	super::Hex::Fn(&sha2::Sha256::digest(Text.as_bytes()))
}

use sha2::Digest as _;
