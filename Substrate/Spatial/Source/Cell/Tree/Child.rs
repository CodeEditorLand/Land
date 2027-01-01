//! # Spatial::Cell::Tree::Child: the child cell at an index
//!
//! ## Contract
//!
//! - `Fn(<Parent>, <Index>) -> Result<u64, String>` MUST return the child cell
//!   at `Index` (`0..=3`) of `Parent`, or an error at level 30.
//!
//! ## Limits
//!
//! - Child `i` replaces the parent's sentinel bit with `2 * i + 1` at the next
//!   two-bit position.

/// The child cell at `Index` (`0..=3`) of `Parent`, or an error at level 30.
/// Child `i` replaces the parent's sentinel bit with `2 * i + 1` at the next
/// two-bit position: `child = parent - lsb + (2i + 1) * (lsb >> 2)`.
pub fn Fn(Parent: u64, Index: u8) -> Result<u64, String> {
	if Index > 3 {
		return Err(format!("S2 child index {Index} is not 0..=3"));
	}

	if super::super::Address::Level::Fn(Parent) >= 30 {
		return Err(format!("S2 cell {Parent:016x} is at level 30"));
	}

	let Lsb = Parent & Parent.wrapping_neg();

	if Lsb == 0 {
		return Err(format!("S2 cell {Parent:016x} is not a valid cell id"));
	}

	let Child_Lsb = Lsb >> 2;

	Ok(Parent - Lsb + (2 * u64::from(Index) + 1) * Child_Lsb)
}
