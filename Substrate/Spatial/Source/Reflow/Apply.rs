//! # Spatial::Reflow::Apply: recompute a row's region and reseal
//!
//! ## Contract
//!
//! - `Fn(<Each>) -> T` MUST clone a row, recompute its region from its path via
//!   `Cell::Region::Cover::Fn`/`Path_Cells::Fn`, then reseal it.
//!
//! ## Limits
//!
//! - No store reads.

/// Recompute a row's region from its path and reseal it.
pub fn Fn<T: super::Row::ReflowRowTrait + Clone>(Each: &T) -> T {
	let mut Out = Each.clone();

	Out.Set_Region(crate::Cell::Region::Cover::Fn(
		&crate::Cell::Region::Path_Cells::Fn(Each.Path()),
	));

	Out.Reseal();

	Out
}
