//! # Spatial::Cell::Address::Key: the canonical cell key
//!
//! ## Contract
//!
//! - `Fn(<ID>) -> String` MUST render a canonical 16-hex cell key.
//!
//! ## Limits
//!
//! - Lowercase hex, zero-padded to 16 digits.

pub fn Fn(ID: u64) -> String { format!("{ID:016x}") }
