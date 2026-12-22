//! # Spatial::Reflow: recompute a row's cover and reseal it
//!
//! ## Contract
//!
//! - `Apply` MUST clone a row, recompute its region from its path via
//!   `Cell::Cover`/`Path_Cells`, then reseal it; `Batch` MUST reflow a slice
//!   and count changed rows; `Stale` MUST return ids whose region disagrees
//!   with their path's cover.
//! - A row implementing `Row` MUST supply id, path, region, region setter and
//!   reseal.
//!
//! ## Limits
//!
//! - Generic over the row trait; concrete S2 row families live in `Store`.
//! - No store reads or batch orchestration here.

use crate::Cell::{Cover, Path_Cells};

/// One reflowable row: its path drives its region, and resealing recomputes its
/// digest.
pub trait Row {

	fn ID(&self) -> &str;

	fn Path(&self) -> &str;

	fn Region(&self) -> &str;

	fn Set_Region(&mut self, Region:String);

	fn Reseal(&mut self);
}

/// Recompute a row's region from its path and reseal it.
pub fn Apply<T:Row + Clone>(Each:&T) -> T {

	let mut Out = Each.clone();

	Out.Set_Region(Cover(&Path_Cells(Each.Path())));

	Out.Reseal();

	Out
}

/// Reflow a batch and count the rows that changed.
pub fn Batch<T:Row + Clone + PartialEq>(Rows:&[T]) -> (Vec<T>, usize) {

	let mut Changed = 0usize;

	let Out = Rows
		.iter()
		.map(|Each| {
			let Out = Apply(Each);

			if Out != *Each {
				Changed += 1;
			}

			Out
		})
		.collect();

	(Out, Changed)
}

/// IDs of rows whose region disagrees with the cover of their path.
pub fn Stale<T:Row>(Rows:&[T]) -> Vec<String> {

	Rows.iter()
		.filter(|Each| Each.Region() != Cover(&Path_Cells(Each.Path())))
		.map(|Each| Each.ID().to_string())
		.collect()
}
