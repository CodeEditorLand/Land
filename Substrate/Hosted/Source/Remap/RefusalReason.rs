//! # Hosted::Remap::RefusalReason: why a structural proof was refused
//!
//! ## Contract
//!
//! - `MissingWitness`: no structural witness was supplied for an opaque map.
//! - `DomainNotBounded`: a modulo or affine map lacks a bounded domain.
//! - `WidthOutOfRange`: a bit swizzle width is outside `1..=64`.
//!   `BitSwizzle::New` refuses that width during construction as
//!   `ProjectError::InvalidKey`, so a `Structural_Proof` cannot be requested
//!   for it; callers classifying the construction refusal may map it to this
//!   reason.
//! - `RankDeficient`: a matrix or bit basis does not have full rank.
//! - `NotAssociative` / `NotCommutative`: a reducer marker promise failed.
//! - `UnsupportedDescriptor`: the descriptor has no structural rule.
//!
//! ## Limits
//!
//! - No free-text detail; `Refusal` pairs the reason with a repair hint.

/// Why a structural proof was refused.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum RefusalReason {

	/// No structural witness was supplied.
	MissingWitness,

	/// The descriptor's source domain is not bounded.
	DomainNotBounded,

	/// The bit width is outside `1..=64`; `BitSwizzle::New` refuses it during
	/// construction as `ProjectError::InvalidKey`.
	WidthOutOfRange,

	/// A matrix or bit basis is rank deficient.
	RankDeficient,

	/// The reducer is not associative.
	NotAssociative,

	/// The reducer is not commutative.
	NotCommutative,

	/// The descriptor has no structural rule.
	UnsupportedDescriptor,
}
