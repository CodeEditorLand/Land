//! # LibraryStore::Knowledge::Adapter: how one Element is derived, gated, measured and applied
//!
//! ## Contract
//!
//! - `Adapter` rows `{ ID, Element, Root, Phases, Derive, Gate, Metric, Apply
//!   }` MUST record one Element's derivation, gate, measurement and apply
//!   declaration.
//! - Rows MUST be declared through `Family!` (`Projection: "adapters"`); a row
//!   not matching declared fields MUST be refused at write.
//!
//! ## Limits
//!
//! - Declaration only; `Family!` derives the typed read/write surface.
//! - The adapter is the product feature; projection and gates hold it current.

Family! {

	Adapter,

	Schema: "Land.Knowledge.Adapter/dev",

	Table: Tabular::Storage::Table::Contract::Capability::Adapter::Const,

	Title: "Adapters",

	Projection: "adapters",

	Field {
		ID: String,

		Element: String,

		Root: String,

		Phases: Vec<String>,

		Derive: String,

		Gate: String,

		Metric: String,

		Apply: String,
	},

	Key: |Each: &Type| Each.ID.clone(),

	Defaults: Vec::new(),

	Validate: |_Store: &std::path::Path, Each: &Type| {
		if Each.ID.is_empty()

			|| Each.Element.is_empty()

			|| Each.Root.is_empty()

			|| Each.Gate.is_empty()

		{
			return Err(String::from(
				"an adapter needs an id, element, root and gate",
			));
		}

		if Each.Phases.is_empty() {
			return Err(format!(
				"adapter `{}` declares no phases",

				Each.ID
			));
		}

		if Each.Root.starts_with('/')

			|| Each.Root.starts_with("~/")

			|| Each.Root.contains("/Users/")

			|| Each.Root.contains('\\')

			|| Each.Root.contains(":/")

		{
			return Err(format!(
				"adapter `{}` names an absolute or machine-local root `{}`",

				Each.ID, Each.Root
			));
		}

		Ok(())
	},

	Message: "every adapter names its id, element, root, phases, derive, gate, metric and apply",
}
