//! # Hosted::Remap::KeepKey: the identity key descriptor
//!
//! ## Contract
//!
//! - `Project` returns a clone of the source key.
//! - `Is_Affine` is `true`; `Structural_Proof` is `Identity`.
//!
//! ## Limits
//!
//! - No value transform; use `EntryDescriptor` when the value changes.

/// Keeps the source key unchanged.
pub struct KeepKey<K> {
	Marker: PhantomData<fn() -> K>,
}

impl<K> KeepKey<K> {
	/// Builds the identity descriptor.
	pub const fn New() -> Self { Self { Marker: PhantomData } }
}

impl<K> Clone for KeepKey<K> {
	fn clone(&self) -> Self { *self }
}

impl<K> Copy for KeepKey<K> {}

impl<K: Key> RemapDescriptor for KeepKey<K> {
	type SourceKey = K;

	type DestinationKey = K;

	fn Project(&self, Source: &K) -> Result<K, ProjectError> {
		Ok(Source.clone())
	}

	fn Is_Affine(&self) -> bool { true }
}

impl<K: Key> StructuralInjectivity for KeepKey<K> {
	fn Structural_Proof(&self) -> Result<StructuralProof, Refusal> {
		Ok(StructuralProof::Identity)
	}
}

use std::marker::PhantomData;

use super::{
	Key::Key,
	ProjectError::ProjectError,
	Refusal::Refusal,
	RemapDescriptor::RemapDescriptor,
	StructuralInjectivity::StructuralInjectivity,
	StructuralProof::StructuralProof,
};
