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

use crate::Inventory::S2;

/// The outcome of reflowing a batch: the resealed rows and how many changed.
pub struct Outcome {
	pub Sequences:Vec<S2::Family::Sequence::Type>,
	pub Flows:Vec<S2::Family::Flow::Type>,

	pub Shapes:Vec<S2::Family::Shape::Type>,

	pub Changed:usize,
}

pub mod ImplRow_Sequence;

pub mod ImplRow_Flow;

pub mod ImplRow_Shape;

pub mod Sequence;

pub mod Flow;

pub mod Shape;

pub mod Stale_Sequences;

pub mod Stale_Flows;

pub mod All;


