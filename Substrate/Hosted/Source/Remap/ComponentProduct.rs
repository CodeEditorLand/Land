//! # Hosted::Remap::ComponentProduct: independent projection per tuple part
//!
//! ## Contract
//!
//! - A source pair `(A, B)` projects to `(First(A), Second(B))`.
//! - `Is_Affine` is true only when both parts are affine.
//! - When both parts are structurally injective, the product is structurally
//!   injective with proof `ComponentProduct`.
//!
//! ## Limits
//!
//! - No cross-part dependency; value-dependent grouping uses `WidenBy`.

/// Two descriptors applied to the two parts of a pair.
pub struct ComponentProduct<A, B> {

	First:A,

	Second:B,
}

impl<A, B> ComponentProduct<A, B> {

	/// Builds the componentwise product.
	pub fn New(First:A, Second:B) -> Self { Self { First, Second } }
}

impl<A, B> RemapDescriptor for ComponentProduct<A, B>
where
	A: RemapDescriptor,

	B: RemapDescriptor,

{

	type SourceKey = (A::SourceKey, B::SourceKey);

	type DestinationKey = (A::DestinationKey, B::DestinationKey);

	fn Project(
		&self,

		Source:&Self::SourceKey,
	) -> Result<Self::DestinationKey, ProjectError> {
		Ok((self.First.Project(&Source.0)?, self.Second.Project(&Source.1)?))
	}

	fn Is_Affine(&self) -> bool {
		self.First.Is_Affine() && self.Second.Is_Affine()
	}
}

impl<A, B> StructuralInjectivity for ComponentProduct<A, B>
where
	A: StructuralInjectivity,

	B: StructuralInjectivity,

{

	fn Structural_Proof(&self) -> Result<StructuralProof, Refusal> {
		let _First = self.First.Structural_Proof()?;

		let _Second = self.Second.Structural_Proof()?;

		Ok(StructuralProof::ComponentProduct)
	}
}

use super::{
	ProjectError::ProjectError,
	Refusal::Refusal,
	RemapDescriptor::RemapDescriptor,
	StructuralInjectivity::StructuralInjectivity,
	StructuralProof::StructuralProof,
};
