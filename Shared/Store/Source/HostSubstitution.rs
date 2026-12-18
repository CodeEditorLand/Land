//! # Store::Host_Substitution: a reversible host swap with its verification
//!
//! ## What this is
//!
//! `Host_Substitution` rows: `{ Id, Contract, From, To, State, Verification,
//! Digest }` - one recorded swap of a host provider (`From` -> `To`) for a
//! contract, the verification that admitted it, and its state: `Active`,
//! `Retired` or `Rollback`. `Swap` derives the reverse row for a rollback; the
//! row is self-sealing.
//!
//! ## Why it exists
//!
//! Retiring a host provider must not delete it: the old provider row and its
//! bindings stay in the store as evidence, so going back is a state change
//! rather than a rewrite. As rows, a swap is recorded with its gate and a
//! rollback is a derived `Rollback` row with a recomputed digest.
//!
//! ## What it refuses
//!
//! - A substitution without an id, contract, from, to or verification.
//! - A swap of a host with itself.
//! - A state outside `Active`, `Retired`, `Rollback`.
//! - A digest that does not match the row.

Family! {

	Host_Substitution,

	Schema: "Land.Knowledge.HostSubstitution/dev",

	Table: Host_Substitution,

	Title: "HostSubstitutions",

	Projection: "host_substitutions",

	Keys: Summary,

	Fields {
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
		for (Field, Value) in [
			("Id", &Each.Id),

			("Contract", &Each.Contract),

			("From", &Each.From),

			("To", &Each.To),

			("Verification", &Each.Verification),
		] {
			if Value.is_empty() {
				return Err(format!("a host substitution needs a {Field}"));
			}
		}

		if Each.From == Each.To {
			return Err(format!(
				"host substitution `{}` swaps `{}` with itself",

				Each.Id, Each.From
			));
		}

		if !matches!(Each.State.as_str(), "Active" | "Retired" | "Rollback") {
			return Err(format!(
				"host substitution `{}` has unknown state `{}`",

				Each.Id, Each.State
			));
		}

		let Computed = Digest_For(Each);

		if Each.Digest != Computed {
			return Err(format!(
				"host substitution `{}` digest `{}` != computed `{Computed}`",

				Each.Id, Each.Digest
			));
		}

		Ok(())
	},

	Message: "every host substitution names its id, contract, from, to, state, verification and digest",
}

/// SHA-256 over the substitution's identity, endpoints, state and verification.
pub fn Digest_For(Each:&Type) -> String {
	crate::Model::Digest_Of(&format!(
		"{}|{}|{}|{}|{}|{}",
		Each.Id,
		Each.Contract,
		Each.From,
		Each.To,
		Each.State,
		Each.Verification
	))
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
		Id:format!("{}~rollback", One.Id),

		Contract:One.Contract.clone(),

		From:One.To.clone(),

		To:One.From.clone(),

		State:String::from("Rollback"),

		Verification:One.Verification.clone(),

		Digest:String::new(),
	};

	Out.Digest = Digest_For(&Out);

	Out
}
