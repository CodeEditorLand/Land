//! # Hosted::Remap::Verified: an unforgeable structural-injectivity token
//!
//! ## Contract
//!
//! - `Plan` and `Proof` are private; `Certify` is the only constructor and
//!   calls `Structural_Proof`.
//! - `Plan` borrows the certified descriptor; `Proof` returns the proof;
//!   `Is_Affine` delegates to the descriptor's truthful answer.
//!
//! ## Limits
//!
//! - The token certifies structural injectivity, not runtime data; a caller
//!   with arbitrary entries still uses `Scanned`.
//!
//! ## Examples
//!
//! Forging the token is a compile error:
//!
//! ```compile_fail
//! use Hosted::Remap::StructuralProof::StructuralProof;
//! use Hosted::Remap::Verified::Verified;
//!
//! let _ = Verified { Plan: 0u32, Proof: StructuralProof::Identity };
//! ```

/// A certified descriptor.
pub struct Verified<R> {
	Plan: R,

	Proof: StructuralProof,
}

impl<R: StructuralInjectivity> Verified<R> {
	/// Certifies a descriptor through its structural proof.
	pub fn Certify(Plan: R) -> Result<Self, Refusal> {
		let Proof = Plan.Structural_Proof()?;

		Ok(Self { Plan, Proof })
	}

	/// Returns the certified descriptor.
	pub fn Plan(&self) -> &R { &self.Plan }

	/// Returns the proof that certified the descriptor.
	pub fn Proof(&self) -> StructuralProof { self.Proof }

	/// Returns the descriptor's truthful affine answer.
	pub fn Is_Affine(&self) -> bool { self.Plan.Is_Affine() }
}

use super::{
	Refusal::Refusal,
	RemapDescriptor::RemapDescriptor,
	StructuralInjectivity::StructuralInjectivity,
	StructuralProof::StructuralProof,
};
