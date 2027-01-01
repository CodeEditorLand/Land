//! # Spatial::Cell::Address::Face: the S2 face of a cell id
//!
//! ## Contract
//!
//! - `Fn(<ID>) -> u8` MUST return the top three bits of the cell id.
//!
//! ## Limits
//!
//! - Face 0..=5 only for valid ids.

/// The S2 face of a cell id (top three bits).
pub fn Fn(ID: u64) -> u8 { (ID >> 61) as u8 }
