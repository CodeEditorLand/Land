//! # Hosted::Remap::Widen: retain the source key as a residue
//!
//! ## Contract
//!
//! - `Project` returns `(Inner.Project(Source), Source)`; the source key is
//!   retained in the second component, so distinct sources cannot collide.
//! - `Is_Affine` is `false`; `Structural_Proof` is `Residue` and does not
//!   require the inner descriptor to be injective.
//!
//! ## Limits
//!
//! - The inner descriptor may still fail; its `ProjectError` is returned.

/// Widens a descriptor by appending the source key as a residue.
pub struct Widen<D> {

	Inner:D,
}

impl<D> Widen<D> {

	/// Wraps one inner descriptor.
	pub fn New(Inner:D) -> Self { Self { Inner } }
}

impl<D> RemapDescriptor for Widen<D>
where
	D: RemapDescriptor,

{

	type SourceKey = D::SourceKey;

	type DestinationKey = (D::DestinationKey, D::SourceKey);

	fn Project(
		&self,

		Source:&Self::SourceKey,
	) -> Result<Self::DestinationKey, ProjectError> {
		let Inner = self.Inner.Project(Source)?;

		Ok((Inner, Source.clone()))
	}

	fn Is_Affine(&self) -> bool { false }
}

impl<D> StructuralInjectivity for Widen<D>
where
	D: RemapDescriptor,

{

	fn Structural_Proof(&self) -> Result<StructuralProof, Refusal> {
		Ok(StructuralProof::Residue)
	}
}

use super::{
	ProjectError::ProjectError,
	Refusal::Refusal,
	RemapDescriptor::RemapDescriptor,
	StructuralInjectivity::StructuralInjectivity,
	StructuralProof::StructuralProof,
};
