//! # Hosted::Remap::Project: an explicitly many-to-one projection
//!
//! ## Contract
//!
//! - `Project` delegates to the inner descriptor.
//! - `Is_Affine` delegates to the inner descriptor.
//! - `Project` never claims structural injectivity; callers pair it with
//!   `Scanned`, `CollisionPolicy::Reject`, or `CollisionPolicy::Reduce`.
//!
//! ## Limits
//!
//! - The wrapper adds no proof and no reduction; it only names the intent.

/// A projection that may be many-to-one.
pub struct Project<D> {

	Inner:D,
}

impl<D> Project<D> {

	/// Wraps one descriptor.
	pub fn New(Inner:D) -> Self { Self { Inner } }
}

impl<D> RemapDescriptor for Project<D>
where
	D: RemapDescriptor,

{

	type SourceKey = D::SourceKey;

	type DestinationKey = D::DestinationKey;

	fn Project(
		&self,

		Source:&Self::SourceKey,
	) -> Result<Self::DestinationKey, ProjectError> {
		self.Inner.Project(Source)
	}

	fn Is_Affine(&self) -> bool { self.Inner.Is_Affine() }
}

use super::{ProjectError::ProjectError, RemapDescriptor::RemapDescriptor};
