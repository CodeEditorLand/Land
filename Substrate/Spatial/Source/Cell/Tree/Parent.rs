//! # Spatial::Cell::Tree::Parent: the parent cell id
//!
//! ## Contract
//!
//! - `Fn(<ID>) -> Option<u64>` MUST return the parent cell id, or `None` for a
//!   face root (level 0).
//!
//! ## Limits
//!
//! - Face roots have no parent.

/// The parent cell id, or `None` for a face root (level 0).
pub fn Fn(ID: u64) -> Option<u64> {
	if super::super::Address::Level::Fn(ID) == 0 {
		return None;
	}

	let Parent_Lsb = (ID & ID.wrapping_neg()) << 2;

	Some((ID & !((Parent_Lsb << 1) - 1)) | Parent_Lsb)
}
