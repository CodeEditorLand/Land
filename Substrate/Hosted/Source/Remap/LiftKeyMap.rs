//! # Hosted::Remap::LiftKeyMap: lift a key-only descriptor to entries
//!
//! ## Contract
//!
//! - `Project_Entry` projects the key and returns the value unchanged.
//! - `Is_Affine` delegates to the lifted descriptor.
//!
//! ## Limits
//!
//! - The value type is carried by the wrapper's type parameter so one
//!   descriptor can serve any payload.

/// Lifts a key-only descriptor over an arbitrary value type.
pub struct LiftKeyMap<R, V> {
	Descriptor: R,

	Marker: PhantomData<fn() -> V>,
}

impl<R, V> LiftKeyMap<R, V> {
	/// Lifts one key descriptor.
	pub fn New(Descriptor: R) -> Self {
		Self { Descriptor, Marker: PhantomData }
	}
}

impl<R, V> EntryDescriptor for LiftKeyMap<R, V>
where
	R: RemapDescriptor,
{
	type SourceKey = R::SourceKey;

	type SourceValue = V;

	type DestinationKey = R::DestinationKey;

	type OutputValue = V;

	fn Project_Entry(
		&self,

		Key: &Self::SourceKey,

		Value: V,
	) -> Result<(Self::DestinationKey, V), ProjectError> {
		let Destination = self.Descriptor.Project(Key)?;

		Ok((Destination, Value))
	}

	fn Is_Affine(&self) -> bool { self.Descriptor.Is_Affine() }
}

use std::marker::PhantomData;

use super::{
	EntryDescriptor::EntryDescriptor,
	ProjectError::ProjectError,
	RemapDescriptor::RemapDescriptor,
};
