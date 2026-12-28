//! # Spatial::Cell::Embed::Cell_Of_Path: derive a cell from path parts
//!
//! ## Contract
//!
//! - `Fn(<Parts>) -> Result<u64, String>` MUST derive the deterministic cell of
//!   a hierarchy path: each part contributes `Part_Levels` levels from its
//!   hash, so `[A]` is the ancestor of `[A, B]`. Refuses a path deeper than the
//!   30 available levels.
//!
//! ## Limits
//!
//! - At most 30 levels across all parts.

/// The deterministic cell of a hierarchy path: each part contributes
/// `Part_Levels` levels from its hash, so `[A]` is the ancestor of `[A, B]`.
/// Refuses a path deeper than the 30 available levels.
pub fn Fn(Parts:&[&str]) -> Result<u64, String> {

	if Parts.len() * usize::from(super::Part_Levels::Const) > 30 {
		return Err(format!(
			"path of {} parts exceeds the 30 S2 levels",

			Parts.len()
		));
	}

	let mut Cell = 1u64 << 60;

	for Part in Parts {
		let Hash = super::Hash::Fn(Part);

		for Step in 0..super::Part_Levels::Const {
			Cell = super::super::Tree::Child::Fn(
				Cell,

				((Hash >> 62u32.saturating_sub(u32::from(Step) * 2)) & 0b11)
					as u8,
			)?;
		}
	}

	Ok(Cell)
}
