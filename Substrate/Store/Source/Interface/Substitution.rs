//! # LibraryStore::Interface::Substitution: what fills a boundary and how it was verified
//!
//! ## Contract
//!
//! - `Substitution` rows `{ ID, Boundary, Contract, Impl, Verification, Retired
//!   }` MUST record one replacement per boundary: contract, implementation,
//!   admitting verification and retirement state.
//! - Rows MUST be declared through `Family!` (`Projection: "substitutions"`); a
//!   substitution without id, boundary, contract, implementation or
//!   verification MUST be refused.
//!
//! ## Limits
//!
//! - Declaration only; verification owns admission.
//! - No second boundary map.

Family! {

	Substitution,

	Schema: "Land.Knowledge.Substitution/dev",

	Table: Tabular::Storage::Table::Model::State::Substitution::Const,

	Title: "Substitutions",

	Projection: "substitutions",

	Field {
		ID: String,

		Boundary: String,

		Contract: String,

		Impl: String,

		Verification: String,

		Retired: bool,
	},

	Key: |Each: &Type| Each.ID.clone(),

	Defaults: Defaults_Decl(),

	Validate: |_Store: &std::path::Path, Each: &Type| {
		if Each.ID.is_empty()

			|| Each.Boundary.is_empty()

			|| Each.Contract.is_empty()

			|| Each.Impl.is_empty()

			|| Each.Verification.is_empty()

		{
			return Err(String::from(
				"a substitution needs an id, boundary, contract, impl and verification",
			));
		}

		Ok(())
	},

	Message: "every substitution names its id, boundary, contract, impl, verification and retired flag",
}

/// The substitutions the store records today.
fn Defaults_Decl() -> Vec<Type> {
	vec![Type {
		ID: String::from("Rest-Command-Scan"),

		Boundary: String::from("VSCode-CommandRegistry"),

		Contract: String::from("Substrate/Store::Command"),

		Impl: String::from(
			"Element/Rest/Configuration/Source/Fact/Declaration/Commands.rs",
		),

		Verification: String::from("cargo test -p Rest --test Facts"),

		Retired: false,
	}]
}
