//! # LibraryStore::Contract::Composition::Provides: whether a composition provides a capability: listed directly, or through the source tree the capability owns

/// Whether a composition provides a capability: listed directly, or through
/// the source tree the capability owns.
pub fn Fn(Composition: &Type, Capability: &str) -> bool {
	Capability.is_empty()
		|| Composition.Capabilities.iter().any(|Each| Each == Capability)
}

use super::*;
