//! # Hosted::Digest::Fnv64: FNV-1a 64-bit digest
//!
//! ## Contract
//!
//! - `Fn(<Bytes>) -> String`: returns the lowercase 16-character hex FNV-1a
//!   64-bit digest of `Bytes` (offset basis `0xcbf29ce484222325`, prime
//!   `0x00000100000001b3`).
//! - `Value::Fn(<Bytes>) -> u64`: the raw 64-bit FNV-1a value (the same hash
//!   `Fn` formats as hex) for numeric consumers such as projection
//!   fingerprints.
//! - `MUST` produce the same text for the same bytes on every call.
//!
//! ## Limits
//!
//! - Non-cryptographic: use `Digest::Bytes` (SHA-256) for integrity or
//!   provenance. This is the one FNV-1a 64-bit owner for value identities and
//!   cache keys.

/// Lowercase 16-character FNV-1a 64-bit hex digest of `Bytes`.
pub fn Fn(Bytes:&[u8]) -> String { format!("{:016x}", Value::Fn(Bytes)) }

pub mod Value;
