//! # Hosted::Remap::StructuralInjectivity: a descriptor with a structural proof
//!
//! ## Contract
//!
//! - `Structural_Proof` returns a named proof only when the descriptor's
//!   constructor-validated preconditions guarantee injectivity.
//! - A refusal carries a reason and a repair hint; it is not an error by itself
//!   until a caller requires a proof.
//!
//! ## Limits
//!
//! - Structural proof does not inspect runtime data; `Scanned` does.

/// A descriptor that can prove its own injectivity structurally.
pub trait StructuralInjectivity: RemapDescriptor {

	/// Returns the structural proof or a typed refusal.
	fn Structural_Proof(&self) -> Result<StructuralProof, Refusal>;
}

use super::{
	Refusal::Refusal,
	RemapDescriptor::RemapDescriptor,
	StructuralProof::StructuralProof,
};
