//! # LibraryStore::Knowledge::Tree::Acc::New: a zeroed tree accumulator with empty maps and sets

impl Acc {
	pub(super) fn New() -> Self {
		Acc {
			Channels: 0,

			Commands: 0,

			Conditions: 0,

			Elements: BBTreeMap::new(),

			Events: 0,

			ExtensionPoints: 0,

			Keybindings: 0,

			Menus: 0,

			Prefixes: BBTreeSet::new(),

			Proxies: 0,

			Schemas: 0,

			Services: 0,

			StateFamilies: 0,
		}
	}
}

use super::*;
