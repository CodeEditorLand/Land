//! # Hosted::Remap::WidenBy: derive an outer group from key and value
//!
//! ## Contract
//!
//! - `Project_Entry` calls `Group(Key, Value)`, then returns `((group, Key),
//!   Value)`; the source key is retained as the inner residue, so distinct
//!   sources cannot collide.
//! - `Is_Affine` is always `false`.
//!
//! ## Limits
//!
//! - The group function may fail with a typed `ProjectError`.

/// Widens entries by deriving an outer group from key and value.
pub struct WidenBy<K, V, G, F> {

	Group:F,

	Marker:PhantomData<fn(&K, &V) -> G>,
}

impl<K, V, G, F> WidenBy<K, V, G, F>
where
	K: Key,

	G: Key,

	F: Fn(&K, &V) -> Result<G, ProjectError>,

{

	/// Wraps one group function.
	pub fn New(Group:F) -> Self { Self { Group, Marker:PhantomData } }
}

impl<K, V, G, F> EntryDescriptor for WidenBy<K, V, G, F>
where
	K: Key,

	G: Key,

	F: Fn(&K, &V) -> Result<G, ProjectError>,

{

	type SourceKey = K;

	type SourceValue = V;

	type DestinationKey = (G, K);

	type OutputValue = V;

	fn Project_Entry(
		&self,

		Key:&K,

		Value:V,
	) -> Result<((G, K), V), ProjectError> {
		let Group = (self.Group)(Key, &Value)?;

		Ok(((Group, Key.clone()), Value))
	}

	fn Is_Affine(&self) -> bool { false }
}

use std::marker::PhantomData;

use super::{
	EntryDescriptor::EntryDescriptor,
	Key::Key,
	ProjectError::ProjectError,
};
