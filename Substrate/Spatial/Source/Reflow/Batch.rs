//! # Spatial::Reflow::Batch: reflow a slice and count changes
//!
//! ## Contract
//!
//! - `Fn(Rows) -> (Vec<T>, usize)` MUST reflow a slice and count the rows that
//!   changed.
//!
//! ## Limits
//!
//! - In-memory only; no store writes.

/// Reflow a batch and count the rows that changed.
pub fn Fn<T: super::Row::ReflowRowTrait + Clone + PartialEq>(
	Rows: &[T],
) -> (Vec<T>, usize) {
	let mut Changed = 0usize;

	let Out = Rows
		.iter()
		.map(|Each| {
			let Out = super::Apply::Fn(Each);

			if Out != *Each {
				Changed += 1;
			}

			Out
		})
		.collect();

	(Out, Changed)
}
