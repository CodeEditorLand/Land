//! # Hosted::Remap::MapKey: an opaque key projection
//!
//! ## Contract
//!
//! - `Map` is called for every source key and returns a destination key or a
//!   typed `ProjectError`.
//! - `Is_Affine` is always `false`; an opaque closure has no structural proof
//!   and must use `Scanned` for injectivity.
//!
//! ## Limits
//!
//! - The closure is not inspected; it cannot satisfy `StructuralInjectivity`.

/// An opaque key projection.
pub struct MapKey<K, D, F> {

	Map:F,

	Marker:PhantomData<fn(&K) -> D>,
}

impl<K, D, F> MapKey<K, D, F>
where
	K: Key,

	D: Key,

	F: Fn(&K) -> Result<D, ProjectError>,

{

	/// Wraps one key projection.
	pub fn New(Map:F) -> Self { Self { Map, Marker:PhantomData } }
}

impl<K, D, F> RemapDescriptor for MapKey<K, D, F>
where
	K: Key,

	D: Key,

	F: Fn(&K) -> Result<D, ProjectError>,

{

	type SourceKey = K;

	type DestinationKey = D;

	fn Project(&self, Source:&K) -> Result<D, ProjectError> {
		(self.Map)(Source)
	}

	fn Is_Affine(&self) -> bool { false }
}

use std::marker::PhantomData;

use super::{
	Key::Key,
	ProjectError::ProjectError,
	RemapDescriptor::RemapDescriptor,
};
