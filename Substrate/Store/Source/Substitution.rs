//! # Store::Substitution: what fills a boundary and how it was verified
//!
//! ## What this is
//!
//! `Substitution` rows: `{ Id, Boundary, Contract, Impl, Verification, Retired
//! }`
//! - one row per boundary a replacement implementation fills, naming the
//! contract it satisfies, the implementation, the verification that admitted
//! it, and whether it has since been retired.
//!
//! Declared through `Family!` (`Projection: "substitutions"`).
//!
//! ## What it refuses
//!
//! - A substitution without an id, boundary, contract, implementation or
//!   verification.

Family! {

	Substitution,

	Schema: "Land.Knowledge.Substitution/dev",

	Table: Substitution,

	Title: "Substitutions",

	Projection: "substitutions",

	Field {
		Id: String,

		Boundary: String,

		Contract: String,

		Impl: String,

		Verification: String,

		Retired: bool,
	},

	Key: |Each: &Type| Each.Id.clone(),

	Defaults: Defaults_Decl(),

	Validate: |_Store: &std::path::Path, Each: &Type| {
		if Each.Id.is_empty()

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
		Id:String::from("Rest-Command-Scan"),

		Boundary:String::from("VSCode-CommandRegistry"),

		Contract:String::from("Substrate/Store::Command"),

		Impl:String::from(
			"Element/Rest/Configuration/Source/Facts/Commands.rs",
		),

		Verification:String::from("cargo test -p Rest --test Facts"),

		Retired:false,
	}]
}
