//! # Identity::Hex: bytes, spelled the one way every digest is spelled
//!
//! ## Contract
//!
//! - `Fn(Bytes:&[u8]) -> String`: encode every byte as two lowercase
//!   hexadecimal characters.
//! - `MUST` use lowercase hexadecimal, two characters per byte (mechanism:
//!   `Hosted::Hex::Fn`).
//! - Refuses a hash, uppercase, a prefix and truncation (mechanism: takes bytes
//!   and returns the full lowercase string).
//!
//! ## Limits
//!
//! - Does not hash the bytes; the caller supplies the digest bytes.
//! - Does not add a `sha256:` prefix or truncate the result.
//!
//! Because: every digest ends as 32 bytes that must become one string, and
//! one spelling keeps a filename, a database value and a comparison equal.

/// The lowercase hexadecimal spelling of the bytes, two characters per byte.
pub fn Fn(Bytes: &[u8]) -> String { Hosted::Hex::Fn(Bytes) }
