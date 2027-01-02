//! # LibraryStore::Inventory::Surface::Census: count surfaces per mechanism and status, sorted by mechanism

/// Count surfaces per mechanism and status, sorted by mechanism.
pub fn Fn(Store: &std::path::Path) -> Result<Vec<Census_Row>, String> {
	let mut By: bbtree::unsync::BBTreeMap<String, Census_Row> =
		bbtree::unsync::BBTreeMap::new();

	for Each in Read(Store)? {
		let Entry = By.entry(Each.Mechanism.clone()).or_insert_with(|| {
			Census_Row {
				Declared: 0,

				Derived: 0,

				Hole: 0,

				Mechanism: Each.Mechanism.clone(),

				Observed: 0,

				Total: 0,
			}
		});

		Entry.Total += 1;

		match Each.Status.as_str() {
			crate::Foundation::Vocabulary::Status::Derived::Const => {
				Entry.Derived += 1
			},

			crate::Foundation::Vocabulary::Status::Declared::Const => {
				Entry.Declared += 1
			},

			crate::Foundation::Vocabulary::Status::Observed::Const => {
				Entry.Observed += 1
			},

			crate::Foundation::Vocabulary::Status::Hole::Const => {
				Entry.Hole += 1
			},

			_ => {},
		}
	}

	Ok(By.into_values().collect())
}

use super::*;
