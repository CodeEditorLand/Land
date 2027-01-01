//! # Hosted::Remap::RemapDescriptor: a pure source-key to destination-key map
//!
//! ## Contract
//!
//! - `Project` is total over the declared source domain or returns a typed
//!   `ProjectError`; it never wraps arithmetic silently.
//! - `Is_Affine` is conservative and truthful: `true` permits linear
//!   stride-stepping consumers, `false` forbids that assumption.
//! - Descriptors are pure values: projecting the same key twice yields the same
//!   destination or the same error.
//!
//! ## Limits
//!
//! - A descriptor alone does not claim injectivity; `StructuralInjectivity`
//!   supplies a proof and `Scanned` supplies a runtime scan.

/// A pure key projection.
pub trait RemapDescriptor {

	/// The source key type.
	type SourceKey: Key;

	/// The destination key type.
	type DestinationKey: Key;

	/// Projects one source key into its destination key.
	fn Project(
		&self,

		Source:&Self::SourceKey,
	) -> Result<Self::DestinationKey, ProjectError>;

	/// Whether linear stride-stepping consumers may treat this map as affine.
	fn Is_Affine(&self) -> bool { false }
}

use super::{Key::Key, ProjectError::ProjectError};
