//! # LibraryStore::Contract::Composition::Provides_Capability: whether a composition provides a capability row: listed by id, or through one of its `Roots` matching the capability's `Tree`

/// Whether a composition provides a capability row: listed by id, or through
/// one of its `Roots` matching the capability's `Tree`.
pub fn Fn(
	Composition: &Type,

	Capability: &crate::Contract::Capability::Type,
) -> bool {
	Provides::Fn(Composition, &Capability.ID)
		|| (!Capability.Tree.is_empty()
			&& Composition.Roots.iter().any(|Root| Root == &Capability.Tree))
}

use super::*;
