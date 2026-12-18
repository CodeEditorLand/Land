//! # Store::S2Reflow: recompute an S2 row's cover and digest from its path
//!
//! ## Contract
//!
//! - `Cover`/`Path_Cells` are re-exported from `Spatial::Cell`; `Sequence`/`Flow`/`Shape` MUST rebuild `Region` from `Path` and recompute `Digest`.
//! - `Stale` MUST list rows whose cover disagrees with their path; `All` MUST
//!   reflow a batch and count changed rows.
//! - A non-16-hex path cell MUST be left out of the cover; validation refuses
//!   the row separately.
//!
//! ## Limits
//!
//! - Reflow is a pure function of the rows; path keeps order, cover is the
//!   canonical set.
//! - No runtime repair outside the reflow.
//! - A row with no path cells: cover is empty.

use crate::{S2Flow, S2Sequence, S2Shape};

pub use ::Spatial::Cell::{Cover, Path_Cells};

/// Recompute a sequence's cover from its path and reseal it.
pub fn Sequence(Each:&S2Sequence::Type) -> S2Sequence::Type {
	let mut Out = Each.clone();

	Out.Region = Cover(&Path_Cells(&Each.Path));

	Out.Digest = S2Sequence::Digest_For(&Out);

	Out
}

/// Recompute a flow's cover from its path and reseal it.
pub fn Flow(Each:&S2Flow::Type) -> S2Flow::Type {
	let mut Out = Each.clone();

	Out.Region = Cover(&Path_Cells(&Each.Path));

	Out.Digest = S2Flow::Digest_For(&Out);

	Out
}

/// Recompute a shape's cover from its path and reseal it.
pub fn Shape(Each:&S2Shape::Type) -> S2Shape::Type {
	let mut Out = Each.clone();

	Out.Region = Cover(&Path_Cells(&Each.Path));

	Out.Digest = S2Shape::Digest_For(&Out);

	Out
}

/// The ids of the sequences whose cover disagrees with their path.
pub fn Stale_Sequences(Row:&[S2Sequence::Type]) -> Vec<String> {
	::Spatial::Cell::Stale(
		&Row.iter()
			.map(|Each| (Each.Id.clone(), Each.Path.clone(), Each.Region.clone()))
			.collect::<Vec<_>>(),
	)
}

/// The ids of the flows whose cover disagrees with their path.
pub fn Stale_Flows(Row:&[S2Flow::Type]) -> Vec<String> {
	::Spatial::Cell::Stale(
		&Row.iter()
			.map(|Each| (Each.Id.clone(), Each.Path.clone(), Each.Region.clone()))
			.collect::<Vec<_>>(),
	)
}

/// The outcome of reflowing a batch: the resealed rows and how many changed.
pub struct Outcome {
	pub Sequences:Vec<S2Sequence::Type>,

	pub Flows:Vec<S2Flow::Type>,

	pub Shapes:Vec<S2Shape::Type>,

	pub Changed:usize,
}

/// Reflow every sequence, flow and shape in the batch.
pub fn All(
	Sequences:&[S2Sequence::Type],

	Flows:&[S2Flow::Type],

	Shapes:&[S2Shape::Type],
) -> Outcome {
	let mut Changed = 0usize;

	let Sequences:Vec<S2Sequence::Type> = Sequences
		.iter()
		.map(|Each| {
			let Out = Sequence(Each);

			if Out != *Each {
				Changed += 1;
			}

			Out
		})
		.collect();

	let Flows:Vec<S2Flow::Type> = Flows
		.iter()
		.map(|Each| {
			let Out = Flow(Each);

			if Out != *Each {
				Changed += 1;
			}

			Out
		})
		.collect();

	let Shapes:Vec<S2Shape::Type> = Shapes
		.iter()
		.map(|Each| {
			let Out = Shape(Each);

			if Out != *Each {
				Changed += 1;
			}

			Out
		})
		.collect();

	Outcome { Sequences, Flows, Shapes, Changed }
}
