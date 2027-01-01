//! # Hosted::Remap::Truncate: a projection that requires a reducer
//!
//! ## Contract
//!
//! - `New` requires the inner descriptor, a `Combine` implementation, and a
//!   `FoldOrder`; dropping a level without a reducer is unrepresentable.
//! - `Project` and `Is_Affine` delegate to the inner descriptor.
//! - `Policy` consumes the truncation into `CollisionPolicy::Reduce`.
//!
//! ## Limits
//!
//! - `Truncate` never claims structural injectivity; it is the explicit
//!   many-to-one path.
//!
//! ## Examples
//!
//! Truncate without a combine is a compile error:
//!
//! ```compile_fail
//! use Hosted::Remap::FoldOrder::FoldOrder;
//! use Hosted::Remap::KeepKey::KeepKey;
//! use Hosted::Remap::Truncate::Truncate;
//!
//! let _ = Truncate::New(KeepKey::<u32>::New(), (), FoldOrder::SourceOrder);
//! ```

/// A truncating descriptor with its required reducer and order.
pub struct Truncate<D, C> {
	Inner: D,

	Combine: C,

	Order: FoldOrder,
}

impl<D, C> Truncate<D, C>
where
	C: Combine,
{
	/// Builds a truncation that must reduce collisions.
	pub fn New(Inner: D, Combine: C, Order: FoldOrder) -> Self {
		Self { Inner, Combine, Order }
	}

	/// Returns the reducer.
	pub fn Combine(&self) -> &C { &self.Combine }

	/// Returns the fold order.
	pub fn Order(&self) -> FoldOrder { self.Order }

	/// Consumes the truncation into its explicit reduce policy.
	pub fn Policy(self) -> CollisionPolicy<C> {
		CollisionPolicy::Reduce { Combine: self.Combine, Order: self.Order }
	}
}

impl<D, C> RemapDescriptor for Truncate<D, C>
where
	D: RemapDescriptor,
	C: Combine,
{
	type SourceKey = D::SourceKey;

	type DestinationKey = D::DestinationKey;

	fn Project(
		&self,

		Source: &Self::SourceKey,
	) -> Result<Self::DestinationKey, ProjectError> {
		self.Inner.Project(Source)
	}

	fn Is_Affine(&self) -> bool { self.Inner.Is_Affine() }
}

use super::{
	CollisionPolicy::CollisionPolicy,
	Combine::Combine,
	FoldOrder::FoldOrder,
	ProjectError::ProjectError,
	RemapDescriptor::RemapDescriptor,
};
