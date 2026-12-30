//! # Hosted::Remap::Compose: sequential composition of two descriptors
//!
//! ## Contract
//!
//! - `First` runs before `Second`; a failure from either is returned without
//!   calling the later descriptor.
//! - `Is_Affine` is true only when both parts are affine.
//! - When both parts are structurally injective, the composition is
//!   structurally injective with proof `Composition`.
//!
//! ## Limits
//!
//! - Composition does not prove injectivity when either part is opaque; use
//!   `Scanned`.

/// Two descriptors applied in order.
pub struct Compose<A, B> {

	First:A,

	Second:B,
}

impl<A, B> Compose<A, B> {

	/// Builds `Second` after `First`.
	pub fn New(First:A, Second:B) -> Self { Self { First, Second } }
}

impl<A, B> RemapDescriptor for Compose<A, B>
where
	A: RemapDescriptor,

	B: RemapDescriptor<SourceKey = A::DestinationKey>,

{

	type SourceKey = A::SourceKey;

	type DestinationKey = B::DestinationKey;

	fn Project(
		&self,

		Source:&Self::SourceKey,
	) -> Result<Self::DestinationKey, ProjectError> {
		let Middle = self.First.Project(Source)?;

		self.Second.Project(&Middle)
	}

	fn Is_Affine(&self) -> bool {
		self.First.Is_Affine() && self.Second.Is_Affine()
	}
}

impl<A, B> StructuralInjectivity for Compose<A, B>
where
	A: StructuralInjectivity,

	B: StructuralInjectivity<SourceKey = A::DestinationKey>,

{

	fn Structural_Proof(&self) -> Result<StructuralProof, Refusal> {
		let _First = self.First.Structural_Proof()?;

		let _Second = self.Second.Structural_Proof()?;

		Ok(StructuralProof::Composition)
	}
}

use super::{
	ProjectError::ProjectError,
	Refusal::Refusal,
	RemapDescriptor::RemapDescriptor,
	StructuralInjectivity::StructuralInjectivity,
	StructuralProof::StructuralProof,
};
