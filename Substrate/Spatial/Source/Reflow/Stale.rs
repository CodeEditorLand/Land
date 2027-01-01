//! # Spatial::Reflow::Stale: ids whose region disagrees with their path
//!
//! ## Contract
//!
//! - `Fn(Rows) -> Vec<String>` MUST return ids whose region disagrees with the
//!   cover of their path.
//!
//! ## Limits
//!
//! - Reads only; no store writes.

/// IDs of rows whose region disagrees with the cover of their path.
pub fn Fn<T:super::Row::ReflowRowTrait>(Rows:&[T]) -> Vec<String> {

	Rows.iter()
		.filter(|Each| {
			Each.Region()

				!= crate::Cell::Region::Cover::Fn(
					&crate::Cell::Region::Path_Cells::Fn(Each.Path()),
				)
		})
		.map(|Each| Each.ID().to_string())
		.collect()
}
