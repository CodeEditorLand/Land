//! # Hosted::Remap::Permute: a validated coordinate permutation
//!
//! ## Contract
//!
//! - `New` accepts only a permutation of `0..N`; a repeated or out-of-range
//!   index is `InvalidKey`.
//! - `Project` returns `[Source[Order[0]], ..., Source[Order[N-1]]]`.
//! - `Is_Affine` is `true`; `Structural_Proof` is `Permutation`.
//!
//! ## Limits
//!
//! - Coordinates are `usize`; this descriptor does not pack or widen keys.

/// A validated permutation of coordinate positions.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct Permute<const N: usize> {

	Order:[usize; N],
}

impl<const N: usize> Permute<N> {

	/// Validates and builds one coordinate permutation.
	pub fn New(Order:[usize; N]) -> Result<Self, ProjectError> {
		let mut Seen = [false; N];

		for Index in Order {
			if Index >= N || Seen[Index] {
				return Err(ProjectError::InvalidKey);
			}

			Seen[Index] = true;
		}

		Ok(Self { Order })
	}

	/// Returns the permutation order.
	pub fn Order(&self) -> [usize; N] { self.Order }
}

impl<const N: usize> RemapDescriptor for Permute<N> {

	type SourceKey = [usize; N];

	type DestinationKey = [usize; N];

	fn Project(&self, Source:&[usize; N]) -> Result<[usize; N], ProjectError> {
		let mut Out = [0usize; N];

		for Index in 0..N {
			Out[Index] = Source[self.Order[Index]];
		}

		Ok(Out)
	}

	fn Is_Affine(&self) -> bool { true }
}

impl<const N: usize> StructuralInjectivity for Permute<N> {

	fn Structural_Proof(&self) -> Result<StructuralProof, Refusal> {
		Ok(StructuralProof::Permutation)
	}
}

use super::{
	ProjectError::ProjectError,
	Refusal::Refusal,
	RemapDescriptor::RemapDescriptor,
	StructuralInjectivity::StructuralInjectivity,
	StructuralProof::StructuralProof,
};
