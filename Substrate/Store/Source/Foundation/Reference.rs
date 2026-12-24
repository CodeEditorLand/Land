//! # LibraryStore::Foundation::Reference: external reference models, catalogued as rows
//!
//! ## Contract
//!
//! - `Reference` rows `{ ID, Source, Concepts, Family }` MUST catalogue one
//!   external model by id and source name only, naming the informed family.
//! - Rows MUST be declared through `Family!` (`Projection: "references"`); a
//!   reference without id, source or family MUST be refused.
//!
//! ## Limits
//!
//! - Never a machine-local path.
//! - Declaration only; no reference outside the catalogue.

Family! {

	Reference,

	Schema: "Land.Knowledge.Reference/dev",

	Table: Tabular::Storage::Table::Model::State::Reference::Const,

	Title: "References",

	Projection: "references",

	Field {
		ID: String,

		Source: String,

		Concepts: Vec<String>,

		Family: String,
	},

	Key: |Each: &Type| Each.ID.clone(),

	Defaults: Defaults_Decl::Fn(),

	Validate: |_Store: &std::path::Path, Each: &Type| {
		if Each.ID.is_empty() || Each.Source.is_empty() || Each.Family.is_empty() {
			return Err(String::from(
				"a reference needs an id, a source and a family",
			));
		}

		Ok(())
	},

	Message: "every reference names an id, a source, its concepts and the family it informs",
}

#[path = "Reference/Defaults_Decl.rs"]
pub mod Defaults_Decl;

#[path = "Reference/None_Reference.rs"]
pub mod None_Reference;

