//! # Spatial::Cell::Tree::Contains: whether a cell is in a subtree
//!
//! ## Contract
//!
//! - `Fn(<Parent>, <Cell>) -> bool` MUST report whether `Cell` is inside the
//!   subtree of `Parent` (same face, level at or below `Parent`).
//!
//! ## Limits
//!
//! - A zero-lsb parent contains nothing.

/// Whether `Cell` is inside the subtree of `Parent` (same face, level at or
/// below `Parent`): the cell's numeric range contains it.
pub fn Fn(Parent:u64, Cell:u64) -> bool {

	if super::super::Address::Face::Fn(Parent)

		!= super::super::Address::Face::Fn(Cell)

	{
		return false;
	}

	let Lsb = Parent & Parent.wrapping_neg();

	if Lsb == 0 {
		return false;
	}

	Cell >= (Parent - (Lsb - 1)) && Cell <= (Parent + (Lsb - 1))
}
