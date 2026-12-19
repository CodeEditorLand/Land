//! # Store::S2Reflow: recompute an S2 row's cover and digest from its path
//!
//! ## Contract
//!
//! - `Cover`/`Path_Cells` are re-exported from `Spatial::Cell`;
//!   `Sequence`/`Flow`/`Shape` MUST rebuild `Region` from `Path` and recompute
//!   `Digest`.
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

pub use ::Spatial::Cell::{Cover, Path_Cells};

use crate::{S2Flow, S2Sequence, S2Shape};

impl ::Spatial::Reflow::Row for S2Sequence::Type {
	fn Id(&self) -> &str { &self.Id }

	fn Path(&self) -> &str { &self.Path }

	fn Region(&self) -> &str { &self.Region }

	fn Set_Region(&mut self, Region:String) { self.Region = Region; }

	fn Reseal(&mut self) { self.Digest = S2Sequence::Digest_For(self); }
}

impl ::Spatial::Reflow::Row for S2Flow::Type {
	fn Id(&self) -> &str { &self.Id }

	fn Path(&self) -> &str { &self.Path }

	fn Region(&self) -> &str { &self.Region }

	fn Set_Region(&mut self, Region:String) { self.Region = Region; }

	fn Reseal(&mut self) { self.Digest = S2Flow::Digest_For(self); }
}

impl ::Spatial::Reflow::Row for S2Shape::Type {
	fn Id(&self) -> &str { &self.Id }

	fn Path(&self) -> &str { &self.Path }

	fn Region(&self) -> &str { &self.Region }

	fn Set_Region(&mut self, Region:String) { self.Region = Region; }

	fn Reseal(&mut self) { self.Digest = S2Shape::Digest_For(self); }
}

/// Recompute a sequence's cover from its path and reseal it.
pub fn Sequence(Each:&S2Sequence::Type) -> S2Sequence::Type {
	::Spatial::Reflow::Apply(Each)
}

/// Recompute a flow's cover from its path and reseal it.
pub fn Flow(Each:&S2Flow::Type) -> S2Flow::Type {
	::Spatial::Reflow::Apply(Each)
}

/// Recompute a shape's cover from its path and reseal it.
pub fn Shape(Each:&S2Shape::Type) -> S2Shape::Type {
	::Spatial::Reflow::Apply(Each)
}

/// The ids of the sequences whose cover disagrees with their path.
pub fn Stale_Sequences(Row:&[S2Sequence::Type]) -> Vec<String> {
	::Spatial::Reflow::Stale(Row)
}

/// The ids of the flows whose cover disagrees with their path.
pub fn Stale_Flows(Row:&[S2Flow::Type]) -> Vec<String> {
	::Spatial::Reflow::Stale(Row)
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
	let (Sequences, Sequence_Changed) = ::Spatial::Reflow::Batch(Sequences);

	let (Flows, Flow_Changed) = ::Spatial::Reflow::Batch(Flows);

	let (Shapes, Shape_Changed) = ::Spatial::Reflow::Batch(Shapes);

	Outcome {
		Sequences,

		Flows,

		Shapes,

		Changed:Sequence_Changed + Flow_Changed + Shape_Changed,
	}
}
