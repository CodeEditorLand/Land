//! # LibraryStore::Inventory::S2::Address::Reflow::All: reflow every sequence, flow and shape in the batch

/// Reflow every sequence, flow and shape in the batch.
pub fn Fn(
	Sequences: &[S2::Family::Sequence::Type],

	Flows: &[S2::Family::Flow::Type],

	Shapes: &[S2::Family::Shape::Type],
) -> Outcome {
	let (Sequences, Sequence_Changed) = Spatial::Reflow::Batch::Fn(Sequences);

	let (Flows, Flow_Changed) = Spatial::Reflow::Batch::Fn(Flows);

	let (Shapes, Shape_Changed) = Spatial::Reflow::Batch::Fn(Shapes);

	Outcome {
		Changed: Sequence_Changed + Flow_Changed + Shape_Changed,

		Flows,

		Sequences,

		Shapes,
	}
}

use super::*;
