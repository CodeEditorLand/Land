//! # Spatial::Cell::Address::Level: the level of a cell id
//!
//! ## Contract
//!
//! - `Fn(<ID>) -> u8` MUST return 30 minus half the trailing-zero count of its
//!   lowest set bit.
//!
//! ## Limits
//!
//! - Saturates at zero.

/// The level of a cell id: 30 minus half the trailing-zero count of its
/// lowest set bit (the sentinel bit at `2 * (30 - level)`).
pub fn Fn(ID: u64) -> u8 {
	let Lsb = ID & ID.wrapping_neg();

	30u8.saturating_sub((Lsb.trailing_zeros() / 2) as u8)
}
