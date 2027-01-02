//! # LibraryStore::Contract::Composition::Provides_With: whether a composition provides a capability named by id, looking the capability up for its tree

/// Whether a composition provides a capability named by id, looking the
/// capability up for its tree.
pub fn Fn(
	Capabilities: &[crate::Contract::Capability::Type],

	Composition: &Type,

	ID: &str,
) -> bool {
	if Provides::Fn(Composition, ID) {
		return true;
	}

	Capabilities
		.iter()
		.find(|Each| Each.ID == ID)
		.map(|Each| Provides_Capability::Fn(Composition, Each))
		.unwrap_or(false)
}

use super::*;
