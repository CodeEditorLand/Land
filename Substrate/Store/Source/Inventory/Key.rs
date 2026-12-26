//! # LibraryStore::Inventory::Key: the keys of keys
//!
//! ## Contract
//!
//! - `Key` rows `{ Family, ID, Source }` MUST be derived from the store's own
//!   tables (capabilities, compositions, routes, reducers, features, checks,
//!   requirements, cfg flags and named Elements).
//! - A key without a family or id MUST be refused at write; duplicate ids
//!   inside a family MUST be refused by `Collect`.
//!
//! ## Limits
//!
//! - Derived key space only; no hand-kept list.
//! - Internal families (`Visibility: Internal`: Reduction, Commitlog, Receipt,
//!   Step, Plan, ProducedBy) are journals and are not keyed; keying them made
//!   every reducer append change the derived key set and the cascade never
//!   settled.
//! - Console, macros and gates ask one place for keys.

Family! {

	Key,

	Schema: "Land.Knowledge.Key/dev",

	Table: Tabular::Storage::Table::Structure::Fault::Key::Const,

	Title: "Key",

	Projection: "key",

	Visibility: Internal,

	Key_Mode: None,

	Field {
		/// `Element` | `Capability` | `Composition` | `Route` | `Reducer` |
		/// `Feature` | `Check` | `Requirement` | `Flag`.
		Family: String,

		ID: String,

		Source: String,
	},

	Key: |Each: &Type| format!("{}/{}", Each.Family, Each.ID),

	Defaults: Vec::new(),

	Validate: |_Store: &std::path::Path, Each: &Type| {
		if Each.Family.is_empty() || Each.ID.is_empty() {
			return Err(String::from("a key needs a family and an id"));
		}

		Ok(())
	},

	Message: "every key names its family, id and source",
}

/// Collect every key family from the tables that already hold them.
pub fn Collect(Store:&Path) -> Result<Vec<Type>, String> {

	let mut Out:Vec<Type> = Vec::new();

	let mut Push = |Family:&str, ID:&str, Source:&str| {
		Out.push(Type {
			Family:Family.to_string(),

			ID:ID.to_string(),

			Source:Source.to_string(),
		});
	};

	let mut Elements:BBTreeSet<String> = BBTreeSet::new();

	for Each in crate::Contract::Capability::Read(Store)? {
		if !Each.Provided_By.is_empty() {
			Elements.insert(Each.Provided_By);
		}
	}

	for Each in crate::Flow::Reducer::Read(Store)? {
		if !Each.Element.is_empty() {
			Elements.insert(Each.Element);
		}
	}

	for Each in crate::Contract::Feature::Read(Store)? {
		if !Each.Element.is_empty() {
			Elements.insert(Each.Element);
		}
	}

	for Family in crate::Foundation::Family::All::Fn() {
		// Internal families are the store's own journals (Reduction, Commitlog,
		// Receipt, Step, Plan, ProducedBy): every reducer run appends a row to
		// one, so deriving their keys would make `Key::Collect` and
		// `Check::Run` chase each other's writes and the cascade would never
		// settle.
		if Family.Visibility == "Internal" {
			continue;
		}

		match Family.Key_Mode {
			Tabular::Record::Descriptor::Key_Mode::Enum::None => {},

			Tabular::Record::Descriptor::Key_Mode::Enum::Summary => {
				let IDs = S!((Family.IDs)(Store) |> Default);

				let Digest = Projective::File::Digest_Of::Fn(&IDs.join("\n"));

				Push(
					Family.Name,

					&format!("{}@{}", IDs.len(), &Digest[..12]),

					Family.Name,
				);
			},

			Tabular::Record::Descriptor::Key_Mode::Enum::Full => {
				for ID in S!((Family.IDs)(Store) |> Default) {
					Push(Family.Name, &ID, Family.Name);
				}
			},
		}
	}

	for Each in crate::Projection::Subscription::Read(Store)? {
		if Each.Consumer == "Cfg" {
			Push("Flag", &Each.Detail, "Subscription");
		}
	}

	for Each in Elements {
		Push("Element", &Each, "Capability/Reducer/Feature");
	}

	Out.sort_by(|A, B| A.Key().cmp(&B.Key()));

	let mut Seen:BBTreeSet<String> = BBTreeSet::new();

	for Each in &Out {
		if Each.Family.is_empty() || Each.ID.is_empty() {
			return Err(String::from("a key needs a family and an id"));
		}

		S!(Guard(
			Seen.insert(Each.Key()),

			format!("duplicate key `{}`", Each.Key())
		));
	}

	Ok(Out)
}

use std::path::Path;

use bbtree::unsync::BBTreeSet;
