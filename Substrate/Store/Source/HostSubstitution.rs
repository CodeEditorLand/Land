//! # Store::Host_Substitution: a reversible host swap with its verification
//!
//! ## Contract
//!
//! - `Host_Substitution` rows `{ Id, Contract, From, To, State, Verification,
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
		Id: String,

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

		/// SHA-256 over `Id|Contract|From|To|State|Verification`.
		Digest: String,
	},

	Key: |Each: &Type| Each.Id.clone(),

	Defaults: Vec::new(),

	Validate: |_Store: &std::path::Path, Each: &Type| {
		crate::Seal::Require(
			"a host substitution",

			&[
				("Id", &Each.Id),

				("Contract", &Each.Contract),

				("From", &Each.From),

				("To", &Each.To),

				("Verification", &Each.Verification),
			],
		)?;

		if Each.From == Each.To {
			return Err(format!(
				"host substitution `{}` swaps `{}` with itself",

				Each.Id, Each.From
			));
		}

		crate::Seal::One_Of(
			"host substitution",

			&Each.Id,

			"state",

			&Each.State,

			&["Active", "Retired", "Rollback"],
		)?;

		crate::Seal::Sealed(
			"host substitution",

			&Each.Id,

			&Each.Digest,

			&Digest_For(Each),
		)?;

		Ok(())
	},

	Message: "every host substitution names its id, contract, from, to, state, verification and digest",
}

/// SHA-256 over the substitution's identity, endpoints, state and verification.
pub fn Digest_For(Each:&Type) -> String {
	crate::Seal::Digest(&[
		&Each.Id,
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

	match Active.as_slice() {
		[] => Ok(None),

		[One] => Ok(Some(*One)),

		Many => {
			let Ids:Vec<&str> =
				Many.iter().map(|Each| Each.Id.as_str()).collect();

			Err(format!(
				"contract `{Contract}` has {} active substitutions: {}",
				Many.len(),
				Ids.join(", ")
			))
		},
	}
}

/// Derive the reverse row for a rollback: `From` and `To` swapped, state
/// `Rollback`, a `~rollback` id suffix and a recomputed digest. The original
/// row is untouched, so the swap stays reversible.
pub fn Swap(One:&Type) -> Type {
	let mut Out = Type {
		Contract:One.Contract.clone(),

		Digest:String::new(),

		From:One.To.clone(),

		Id:format!("{}~rollback", One.Id),

		State:String::from("Rollback"),

		To:One.From.clone(),

		Verification:One.Verification.clone(),
	};

	Out.Digest = Digest_For(&Out);

	Out
}
