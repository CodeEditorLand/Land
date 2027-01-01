//! # LibraryStore::Inventory::S2::Address::Reflow: recompute an S2 row's cover and digest from its path
//!
//! ## Contract
//!
//! - `Cover`/`Path_Cells` live in `Spatial::Cell`; callers use that path;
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

/// The outcome of reflowing a batch: the resealed rows and how many changed.
pub struct Outcome {
	pub Sequences: Vec<S2::Family::Sequence::Type>,

	pub Flows: Vec<S2::Family::Flow::Type>,

	pub Shapes: Vec<S2::Family::Shape::Type>,

	pub Changed: usize,
}

#[path = "Reflow/ImplRow_Sequence.rs"]
pub mod ImplRow_Sequence;

#[path = "Reflow/ImplRow_Flow.rs"]
pub mod ImplRow_Flow;

#[path = "Reflow/ImplRow_Shape.rs"]
pub mod ImplRow_Shape;

#[path = "Reflow/Sequence.rs"]
pub mod Sequence;

#[path = "Reflow/Flow.rs"]
pub mod Flow;

#[path = "Reflow/Shape.rs"]
pub mod Shape;

#[path = "Reflow/Stale_Sequences.rs"]
pub mod Stale_Sequences;

#[path = "Reflow/Stale_Flows.rs"]
pub mod Stale_Flows;

#[path = "Reflow/All.rs"]
pub mod All;

use crate::Inventory::S2;
