//! # LibraryStore::Foundation::Error: tailored, boundary-specific error contracts
//!
//! ## Contract
//!
//! - `Error` rows `{ ID, Boundary, Kind, Code, When, Recovery, Gate }` MUST
//!   model one runtime error a boundary can raise; rows MUST be declared
//!   through `Family!`.
//! - An error without boundary, kind or code MUST be refused.
//!
//! ## Limits
//!
//! - Probes emit typed niche errors, not generic panics.
//! - Declaration only; `Error_Consistent` gates it.

Family! {

	Error,

	Schema: "Land.Knowledge.Error/dev",

	Table: Tabular::Storage::Table::Structure::Fault::Error::Const,

	Title: "Errors",

	Projection: "errors",

	Field {
		ID: String,

		Boundary: String,

		Kind: String,

		Code: String,

		When: String,

		Recovery: String,

		Gate: String,
	},

	Key: |Each: &Type| Each.ID.clone(),

	Defaults: Defaults_Decl::Fn(),

	Validate: |_Store: &std::path::Path, Each: &Type| {
		if Each.ID.is_empty()

			|| Each.Boundary.is_empty()

			|| Each.Kind.is_empty()

			|| Each.Code.is_empty()

		{
			return Err(String::from(
				"an error needs an id, boundary, kind and code",
			));
		}

		let Rest = [&Each.When, &Each.Recovery, &Each.Gate];

		if Rest.iter().any(|Each| Each.is_empty()) {
			return Err(String::from("error contract is missing a field"));
		}

		Ok(())
	},

	Message: "every error contract has id, boundary, kind, code, when, recovery and gate",
}

#[path = "Error/Defaults_Decl.rs"]
pub mod Defaults_Decl;

#[path = "Error/Row.rs"]
pub mod Row;

