//! # Hosted::Remap::Scanned: an injectivity token tied to exact entries
//!
//! ## Contract
//!
//! - `Verify` scans the exact borrowed entries with `VerifyInjectivity`; a
//!   collision returns the deterministic minimum collision before any output is
//!   allocated.
//! - `Entries` returns the exact slice that was scanned; `Plan` returns the
//!   scanned descriptor.
//!
//! ## Limits
//!
//! - The token is valid only for the borrowed slice; it does not certify other
//!   entries or a different descriptor.

/// A runtime-scanned descriptor bound to its entries.
pub struct Scanned<'a, R:RemapDescriptor, V> {

	Entries:&'a [Entry<R::SourceKey, V>],

	Plan:R,
}

impl<'a, R, V> Scanned<'a, R, V>
where
	R: RemapDescriptor,

	R::DestinationKey: Ord,

	R::SourceKey: Ord,

{

	/// Verifies the exact entries and binds the token to them.
	pub fn Verify(
		Entries:&'a [Entry<R::SourceKey, V>],

		Plan:R,
	) -> Result<Self, RemapError<R::SourceKey, R::DestinationKey>> {
		super::VerifyInjectivity::Fn(&Plan, Entries)?;

		Ok(Self { Entries, Plan })
	}

	/// Returns the exact entries that were scanned.
	pub fn Entries(&self) -> &'a [Entry<R::SourceKey, V>] { self.Entries }

	/// Returns the scanned descriptor.
	pub fn Plan(&self) -> &R { &self.Plan }
}

use super::{
	Entry::Entry,
	RemapDescriptor::RemapDescriptor,
	RemapError::RemapError,
};
