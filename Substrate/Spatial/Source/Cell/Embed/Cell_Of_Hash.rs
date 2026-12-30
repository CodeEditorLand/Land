//! # Spatial::Cell::Embed::Cell_Of_Hash: walk a hash into a cell
//!
//! ## Contract
//!
//! - `Fn(<Hash>, <Levels>) -> u64` MUST walk from the face-0 root down `Levels`
//!   levels, two bits of `Hash` per level (top bits first).
//!
//! ## Limits
//!
//! - Levels clamp to 30.

/// Walk from the face-0 root down `Levels` levels, two bits of `Hash` per
/// level (top bits first): the deterministic cell embedding of a text.
pub fn Fn(Hash:u64, Levels:u8) -> u64 {

	let Levels = Levels.min(30);

	let mut Cell = 1u64 << 60;

	for Step in 0..Levels {
		Cell = super::super::Tree::Child::Fn(
			Cell,

			((Hash >> 62u32.saturating_sub(u32::from(Step) * 2)) & 0b11) as u8,
		)
		.unwrap_or(Cell);
	}

	Cell
}
