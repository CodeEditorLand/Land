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
pub fn Collect(Store: &Path) -> Result<Vec<Type>, String> {
	let mut Out: Vec<Type> = Vec::new();

	let mut Elements: BBTreeSet<String> = BBTreeSet::new();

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

	// Each non-internal family's key rows are derived from independent
	// read-only store tables; read them concurrently on the shared Hosted Rayon
	// pool (wasm sequential) and fold in family order below; Out is sorted by
	// key afterwards.
	let Families: Vec<Tabular::Record::Descriptor::RecordDescriptor> =
		crate::Foundation::Family::All::Fn()
			.into_iter()
			.filter(|Family| Family.Visibility() != "Internal")
			.collect();

	let Read_Family =
		|Family: &Tabular::Record::Descriptor::RecordDescriptor| -> Vec<Type> {
			let Name = Family.Name();

			match Family.Key_Mode() {
			Tabular::Record::Descriptor::Key_Mode::DescriptorKey_Mode::None => Vec::new(),

			Tabular::Record::Descriptor::Key_Mode::DescriptorKey_Mode::Summary => {
				let IDs = S!((Family.Hooks.IDs)(Store) |> Default);

				let Digest = Projective::File::Digest_Of::Fn(&IDs.join("\n"));

				vec![Type {
					Family:Name.clone(),

					ID:format!("{}@{}", IDs.len(), &Digest[..12]),

					Source:Name,
				}]
			},

			Tabular::Record::Descriptor::Key_Mode::DescriptorKey_Mode::Full => {
				S!((Family.Hooks.IDs)(Store) |> Default)
					.into_iter()
					.map(|ID| Type {
						Family:Name.clone(),

						ID,

						Source:Name.clone(),
					})
					.collect()
			},
		}
		};

	#[cfg(not(target_family = "wasm"))]
	let Family_Rows: Vec<Vec<Type>> =
		Hosted::Execution::Rayon::Map(&Families, |Family| Read_Family(Family));

	#[cfg(target_family = "wasm")]
	let Family_Rows: Vec<Vec<Type>> =
		Families.iter().map(|Family| Read_Family(Family)).collect();

	for Rows in Family_Rows {
		Out.extend(Rows);
	}

	let mut Push = |Family: &str, ID: &str, Source: &str| {
		Out.push(Type {
			Family: Family.to_string(),

			ID: ID.to_string(),

			Source: Source.to_string(),
		});
	};

	for Each in crate::Projection::Subscription::Read(Store)? {
		if Each.Consumer == "Cfg" {
			Push("Flag", &Each.Detail, "Subscription");
		}
	}

	for Each in Elements {
		Push("Element", &Each, "Capability/Reducer/Feature");
	}

	Out.sort_by(|A, B| A.Key().cmp(&B.Key()));

	let mut Seen: BBTreeSet<String> = BBTreeSet::new();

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
