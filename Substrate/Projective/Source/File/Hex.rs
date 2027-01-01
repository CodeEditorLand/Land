//! # Projective::File::Hex: lowercase hex bytes
//!
//! ## Contract
//!
//! - `Fn(<Bytes>) -> String` MUST return lowercase hex.
//!
//! ## Limits
//!
//! - Delegates to `Kernel::Identity::Hex::Fn`.

/// Lowercase hex, so a digest is comparable as text.
pub fn Fn(Bytes: &[u8]) -> String { Kernel::Identity::Hex::Fn(Bytes) }
