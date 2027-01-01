//! # Kernel::Identity::Hex: one byte slice as lowercase hex
//!
//! ## Contract
//!
//! - `Fn(<Bytes>) -> String`: one byte slice as lowercase hex.
//!
//! ## Limits
//!
//! - Delegates to `Hosted::Hex::Fn`.

/// One byte slice as lowercase hex.
pub fn Fn(Bytes: &[u8]) -> String { Hosted::Hex::Fn(Bytes) }
