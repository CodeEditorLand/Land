//! # Store::Keys: the keys of keys
//!
//! ## What this is
//!
//! The `Keys` table: one row per derived key `{ Family, Id, Source }`,
//! collected from the store's own tables - capabilities, compositions, routes,
//! reducers, features, checks, requirements, cfg flags and the Elements those
//! name. It is the key space of the software itself, derived rather than
//! hand-listed.
//!
//! ## Why it exists
//!
//! Every family used to be a hand-kept list somewhere. `Keys::Collect` reads
//! them back from the rows that already exist, so the REPL, the macros and the
//! gates can ask "what keys are there" in one place.
//!
//! ## What it refuses
//!
//! - A key without a family or id: refused at write.
//! - Duplicate ids inside a family: refused by `Collect`.

use std::{collections::BTreeSet, path::Path};

Family! {

	Keys,

	Schema: "Land.Knowledge.Key/dev",

	Table: Keys,

	Title: "Keys",

	Projection: "keys",

	Visibility: Internal,

	Fields {
		/// `Element` | `Capability` | `Composition` | `Route` | `Reducer` |
		/// `Feature` | `Check` | `Requirement` | `Flag`.
		Family: String,

		Id: String,

		Source: String,
	},

	Key: |Each: &Type| format!("{}/{}", Each.Family, Each.Id),

	Defaults: Vec::new(),

	Validate: |_Store: &std::path::Path, Each: &Type| {
		if Each.Family.is_empty() || Each.Id.is_empty() {
			return Err(String::from("a key needs a family and an id"));
		}

		Ok(())
	},

	Message: "every key names its family, id and source",
}

/// Collect every key family from the tables that already hold them.
pub fn Collect(Store:&Path) -> Result<Vec<Type>, String> {
	let mut Out:Vec<Type> = Vec::new();

	let mut Push = |Family:&str, Id:&str, Source:&str| {
		Out.push(Type {
			Family:Family.to_string(),

			Id:Id.to_string(),

			Source:Source.to_string(),
		});
	};

	let mut Elements:BTreeSet<String> = BTreeSet::new();

	for Each in crate::Capability::Read(Store)? {
		if !Each.Provided_By.is_empty() {
			Elements.insert(Each.Provided_By);
		}
	}

	for Each in crate::Reducer::Read(Store)? {
		Push("Reducer", &Each.Id, "Reducer");

		if !Each.Element.is_empty() {
			Elements.insert(Each.Element);
		}
	}

	for Each in crate::Feature::Read(Store)? {
		if !Each.Element.is_empty() {
			Elements.insert(Each.Element);
		}
	}

	for Each in crate::Check::Read(Store)? {
		Push("Check", &Each.Id, "Check");
	}

	for Each in crate::Requirement::Read(Store)? {
		Push("Requirement", &Each.Key(), "Requirement");
	}

	for Family in crate::Family::All() {
		match Family.Keys {
			crate::Family::Keys_Mode::None => {},

			crate::Family::Keys_Mode::Summary => {
				let Ids = (Family.Ids)(Store).unwrap_or_default();

				let Digest = crate::Model::Digest_Of(&Ids.join("\n"));

				Push(
					Family.Name,
					&format!("{}@{}", Ids.len(), &Digest[..12]),
					Family.Name,
				);
			},

			crate::Family::Keys_Mode::Full => {
				for Id in (Family.Ids)(Store).unwrap_or_default() {
					Push(Family.Name, &Id, Family.Name);
				}
			},
		}
	}

	for Each in crate::Subscription::Read(Store)? {
		if Each.Consumer == "Cfg" {
			Push("Flag", &Each.Detail, "Subscription");
		}
	}

	for Each in Elements {
		Push("Element", &Each, "Capability/Reducer/Feature");
	}

	Out.sort_by(|A, B| A.Key().cmp(&B.Key()));

	let mut Seen:BTreeSet<String> = BTreeSet::new();

	for Each in &Out {
		if Each.Family.is_empty() || Each.Id.is_empty() {
			return Err(String::from("a key needs a family and an id"));
		}

		if !Seen.insert(Each.Key()) {
			return Err(format!("duplicate key `{}`", Each.Key()));
		}
	}

	Ok(Out)
}
