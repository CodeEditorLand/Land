//! # Kernel::Identity::Digests: digests and verification
//!
//! Router for the digest children; each child owns its contract.

#[path = "Digest.rs"]
pub mod Digest;

#[path = "DigestOf.rs"]
pub mod DigestOf;

#[path = "DigestParts.rs"]
pub mod DigestParts;

#[path = "DigestRows.rs"]
pub mod DigestRows;

#[path = "DigestBytes.rs"]
pub mod DigestBytes;

#[path = "Hex.rs"]
pub mod Hex;

#[path = "Verify.rs"]
pub mod Verify;
