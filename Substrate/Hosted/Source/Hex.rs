//! # Hosted::Hex: lowercase hex encoding and hexadecimal decoding
//!
//! ## Contract
//!
//! - `Fn(<Bytes>) -> String`: encodes bytes as lowercase hexadecimal, two
//!   characters per byte.
//! - `MUST` produce the same text for the same bytes on every call.
//! - `Decode::Fn(<Content>) -> Result<Vec<u8>, String>`: decodes hexadecimal
//!   text (ignoring whitespace) into bytes and refuses an odd digit count or a
//!   non-hex character without panicking.
//!
//! ## Limits
//!
//! - Callers hash with `sha2` (or `super::Digest::Bytes`) and pass the digest
//!   bytes here; this module does not hash.
//! - `Fn` encodes only; decoding lives in `Decode` and carries no product error
//!   prefix.

pub mod Decode;

/// Lower-case hex encoding of bytes.
pub fn Fn(Bytes: &[u8]) -> String { hex::encode(Bytes) }
