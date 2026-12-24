//! # LibraryStore::Host_Substitution: a reversible host swap with its verification
//!
//! ## Contract
//!
//! - `Host_Substitution` rows `{ ID, Contract, From, To, State, Verification,
//!   Digest }` MUST record one host swap (`From` -> `To`), its admitting
//!   verification and state (`Active`, `Retired`, `Rollback`); `Swap` MUST
//!   derive the reverse rollback row; rows are self-sealing.
//! - A substitution without id, contract, from, to or verification, a
//!   self-swap, or a state outside the three MUST be refused.
//!
//! ## Limits
//!
//! - The old provider row and bindings stay as evidence; going back is a state
//!   change, not a rewrite.
//! - Rollback is a derived `Rollback` row with recomputed digest.
//! - A digest that does not match the row.

Family! {

	Host_Substitution,

	Schema: "Land.Knowledge.HostSubstitution/dev",

	Table: Tabular::Storage::Table::Host::Adapter::Host_Substitution::Const,

	Title: "HostSubstitutions",

	Projection: "host_substitutions",

	Key_Mode: Summary,

	Field {
		/// Stable substitution id (`Tauri-to-GPUI`).
		ID: String,

		/// The `Host_Contract` id the swap covers.
		Contract: String,

		/// The host being replaced.
		From: String,

		/// The host taking over.
		To: String,

		/// `Active` | `Retired` | `Rollback`.
		State: String,

		/// The gate or test that admitted the swap.
		Verification: String,

		/// SHA-256 over `ID|Contract|From|To|State|Verification`.
		Digest: String,
	},

	Key: |Each: &Type| Each.ID.clone(),

	Defaults: Vec::new(),

	Validate: |_Store: &std::path::Path, Each: &Type| {
		Operational::Seal::Require::Fn(
			"a host substitution",

			&[
				("Id", &Each.ID),

				("Contract", &Each.Contract),

				("From", &Each.From),

				("To", &Each.To),

				("Verification", &Each.Verification),
			],
		)?;

		if Each.From == Each.To {
			return Err(format!(
				"host substitution `{}` swaps `{}` with itself",

				Each.ID, Each.From
			));
		}

		Operational::Seal::One_Of::Fn(
			"host substitution",

			&Each.ID,

			"state",

			&Each.State,

			&["Active", "Retired", "Rollback"],
		)?;

		Operational::Seal::Sealed::Fn(
			"host substitution",

			&Each.ID,

			&Each.Digest,

			&Digest_For::Fn(Each),
		)?;

		Ok(())
	},

	Message: "every host substitution names its id, contract, from, to, state, verification and digest",
}

#[path = "Substitution/Digest_For.rs"]
pub mod Digest_For;

#[path = "Substitution/Current.rs"]
pub mod Current;

#[path = "Substitution/Swap.rs"]
pub mod Swap;

