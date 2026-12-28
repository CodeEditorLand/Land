//! # Spatial::Cell::Tree::Range: the key bounds of a subtree
//!
//! ## Contract
//!
//! - `Fn(<Cell>) -> (String, String)` MUST return the inclusive key bounds of a
//!   cell's subtree for a range scan: `(key(min), key(max))`.
//!
//! ## Limits
//!
//! - A zero-lsb cell is its own range.

/// The inclusive key bounds of a cell's subtree for a range scan:
/// `(key(min), key(max))`.
pub fn Fn(Cell:u64) -> (String, String) {

	let Lsb = Cell & Cell.wrapping_neg();

	if Lsb == 0 {
		return (
			super::super::Address::Key::Fn(Cell),

			super::super::Address::Key::Fn(Cell),
		);
	}

	(
		super::super::Address::Key::Fn(Cell - (Lsb - 1)),

		super::super::Address::Key::Fn(Cell + (Lsb - 1)),
	)
}
