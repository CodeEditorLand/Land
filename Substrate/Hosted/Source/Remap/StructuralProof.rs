//! # Hosted::Remap::StructuralProof: a named structural injectivity proof
//!
//! ## Contract
//!
//! - Each variant names the structural reason an injective fast path is
//!   allowed.
//! - `Is_Affine` is conservative: only identity, permutation, monotone affine,
//!   affine packing and full-rank affine proofs are true.
//! - `Composition` and `ComponentProduct` are structural proofs without a
//!   per-part affine flag; `Is_Affine` therefore stays `false` for them.
//!
//! ## Limits
//!
//! - The proof names the reason; the descriptor's `Is_Affine` remains the
//!   authoritative affine answer.

/// A structural injectivity proof.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum StructuralProof {

	/// The source key is kept unchanged.
	Identity,

	/// The coordinates are a validated permutation.
	Permutation,

	/// The source key is retained as an inner residue.
	Residue,

	/// Both parts of a tuple are independently proved injective.
	ComponentProduct,

	/// Two proved injective descriptors are composed.
	Composition,

	/// A non-zero integer affine map is strictly monotone.
	MonotoneAffine,

	/// Checked Euclidean affine packing.
	AffinePacking,

	/// A full-rank integer affine matrix.
	FullRankAffine,

	/// Contiguous modulo on an interval shorter than the modulus.
	ContiguousModulo,

	/// A full-rank GF(2)-linear bit swizzle.
	BitSwizzle,

	/// An exhaustive or facet-supplied proof.
	Exhaustive,
}

impl StructuralProof {

	/// Whether the proof itself guarantees an affine map.
	pub fn Is_Affine(&self) -> bool {
		matches!(
			self,

			Self::Identity
				| Self::Permutation
				| Self::MonotoneAffine
				| Self::AffinePacking
				| Self::FullRankAffine
		)
	}
}
