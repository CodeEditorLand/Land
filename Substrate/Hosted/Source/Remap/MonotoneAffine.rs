//! # Hosted::Remap::MonotoneAffine: checked `a * k + b` with `a != 0`
//!
//! ## Contract
//!
//! - `New` refuses a zero factor as `InvalidKey`.
//! - `Project` uses checked multiply and add; overflow is `ArithmeticOverflow`.
//! - `Is_Affine` is `true`; `Structural_Proof` is `MonotoneAffine`.
//!
//! ## Limits
//!
//! - Signed `i64` only; unsigned domains use `AffinePacking` or
//!   `ContiguousModulo`.

/// A strictly monotone integer affine map.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct MonotoneAffine {
	Factor: i64,

	Offset: i64,
}

impl MonotoneAffine {
	/// Builds `a * k + b` with a non-zero factor.
	pub fn New(Factor: i64, Offset: i64) -> Result<Self, ProjectError> {
		if Factor == 0 {
			return Err(ProjectError::InvalidKey);
		}

		Ok(Self { Factor, Offset })
	}
}

impl RemapDescriptor for MonotoneAffine {
	type SourceKey = i64;

	type DestinationKey = i64;

	fn Project(&self, Source: &i64) -> Result<i64, ProjectError> {
		Source
			.checked_mul(self.Factor)
			.and_then(|Value| Value.checked_add(self.Offset))
			.ok_or(ProjectError::ArithmeticOverflow)
	}

	fn Is_Affine(&self) -> bool { true }
}

impl StructuralInjectivity for MonotoneAffine {
	fn Structural_Proof(&self) -> Result<StructuralProof, Refusal> {
		Ok(StructuralProof::MonotoneAffine)
	}
}

use super::{
	ProjectError::ProjectError,
	Refusal::Refusal,
	RemapDescriptor::RemapDescriptor,
	StructuralInjectivity::StructuralInjectivity,
	StructuralProof::StructuralProof,
};
