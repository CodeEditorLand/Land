//! # Hosted::Remap::ContiguousModulo: `k mod p` on a bounded interval
//!
//! ## Contract
//!
//! - `New` requires `p > 0`, `lower <= upper`, and `upper - lower < p`;
//!   otherwise `InvalidKey`.
//! - `Project` refuses a source outside `lower..=upper` as `OutOfBounds`;
//!   inside the interval `k mod p` is injective by the constructor bound.
//! - `Is_Affine` is `false`; `Structural_Proof` is `ContiguousModulo`.
//!
//! ## Limits
//!
//! - Unsigned `u64` interval only.

/// Contiguous modulo on a domain interval shorter than the modulus.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct ContiguousModulo {
	Modulus: u64,

	Lower: u64,

	Upper: u64,
}

impl ContiguousModulo {
	/// Builds a bounded modulo descriptor.
	pub fn New(
		Modulus: u64,

		Lower: u64,

		Upper: u64,
	) -> Result<Self, ProjectError> {
		if Modulus == 0 || Lower > Upper || Upper - Lower >= Modulus {
			return Err(ProjectError::InvalidKey);
		}

		Ok(Self { Modulus, Lower, Upper })
	}
}

impl RemapDescriptor for ContiguousModulo {
	type SourceKey = u64;

	type DestinationKey = u64;

	fn Project(&self, Source: &u64) -> Result<u64, ProjectError> {
		if *Source < self.Lower || *Source > self.Upper {
			return Err(ProjectError::OutOfBounds);
		}

		Ok(*Source % self.Modulus)
	}

	fn Is_Affine(&self) -> bool { false }
}

impl StructuralInjectivity for ContiguousModulo {
	fn Structural_Proof(&self) -> Result<StructuralProof, Refusal> {
		Ok(StructuralProof::ContiguousModulo)
	}
}

use super::{
	ProjectError::ProjectError,
	Refusal::Refusal,
	RemapDescriptor::RemapDescriptor,
	StructuralInjectivity::StructuralInjectivity,
	StructuralProof::StructuralProof,
};
