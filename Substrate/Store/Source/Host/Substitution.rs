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

	Table: Host_Substitution,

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
		Operational::Seal::Require(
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

		Operational::Seal::One_Of(
			"host substitution",

			&Each.ID,

			"state",

			&Each.State,

			&["Active", "Retired", "Rollback"],
		)?;

		Operational::Seal::Sealed(
			"host substitution",

			&Each.ID,

			&Each.Digest,

			&Digest_For(Each),
		)?;

		Ok(())
	},

	Message: "every host substitution names its id, contract, from, to, state, verification and digest",
}

/// SHA-256 over the substitution's identity, endpoints, state and verification.
pub fn Digest_For(Each:&Type) -> String {

	Operational::Seal::Digest(&[
		&Each.ID,

		&Each.Contract,

		&Each.From,

		&Each.To,

		&Each.State,

		&Each.Verification,
	])
}

/// The active substitution for one contract, if exactly one is active; two
/// active swaps refuse by name.
pub fn Current<'a>(
	Contract:&str,

	Substitutions:&'a [Type],
) -> Result<Option<&'a Type>, String> {

	let Active:Vec<&Type> = Substitutions
		.iter()
		.filter(|Each| Each.Contract == Contract && Each.State == "Active")
		.collect();

	Ok(::Kernel::Identity::Unique(
		&Active,

		|Each| Each.ID.as_str(),

		&format!("contract `{Contract}`"),

		"active substitutions",
	)?
	.copied())
}

/// Derive the reverse row for a rollback: `From` and `To` swapped, state
/// `Rollback`, a `~rollback` id suffix and a recomputed digest. The original
/// row is untouched, so the swap stays reversible.
pub fn Swap(One:&Type) -> Type {

	let mut Out = Type {
		Contract:One.Contract.clone(),

		Digest:String::new(),

		From:One.To.clone(),

		ID:format!("{}~rollback", One.ID),

		State:String::from("Rollback"),

		To:One.From.clone(),

		Verification:One.Verification.clone(),
	};

	Out.Digest = Digest_For(&Out);

	Out
}
