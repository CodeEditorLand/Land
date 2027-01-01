//! # Hosted::Remap::AffinePacking: checked `(i, j) -> i * width + j`
//!
//! ## Contract
//!
//! - `New` refuses a zero width as `InvalidKey`.
//! - `Project` requires `0 <= j < width`; a larger column is `OutOfBounds`; `i
//!   * width + j` uses checked arithmetic.
//! - `Is_Affine` is `true`; `Structural_Proof` is `AffinePacking`.
//!
//! ## Limits
//!
//! - Coordinates are `usize`; the packing width is fixed at construction.

/// Checked Euclidean affine packing of two coordinates.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct AffinePacking {

	Width:usize,
}

impl AffinePacking {

	/// Builds a packing with `Width > 0`.
	pub fn New(Width:usize) -> Result<Self, ProjectError> {
		if Width == 0 {
			return Err(ProjectError::InvalidKey);
		}

		Ok(Self { Width })
	}

	/// Returns the packing width.
	pub fn Width(&self) -> usize { self.Width }
}

impl RemapDescriptor for AffinePacking {

	type SourceKey = (usize, usize);

	type DestinationKey = usize;

	fn Project(&self, Source:&(usize, usize)) -> Result<usize, ProjectError> {
		if Source.1 >= self.Width {
			return Err(ProjectError::OutOfBounds);
		}

		Source
			.0
			.checked_mul(self.Width)
			.and_then(|Value| Value.checked_add(Source.1))
			.ok_or(ProjectError::ArithmeticOverflow)
	}

	fn Is_Affine(&self) -> bool { true }
}

impl StructuralInjectivity for AffinePacking {

	fn Structural_Proof(&self) -> Result<StructuralProof, Refusal> {
		Ok(StructuralProof::AffinePacking)
	}
}

use super::{
	ProjectError::ProjectError,
	Refusal::Refusal,
	RemapDescriptor::RemapDescriptor,
	StructuralInjectivity::StructuralInjectivity,
	StructuralProof::StructuralProof,
};
