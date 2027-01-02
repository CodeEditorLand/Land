//! # LibraryStore::Interface::Host::Dispersion::Substitution::Swap: derive the reverse row for a rollback: `From` and `To` swapped, state `Rollback`, a `~rollback` id suffix and a recomputed digest

/// Derive the reverse row for a rollback: `From` and `To` swapped, state
/// `Rollback`, a `~rollback` id suffix and a recomputed digest. The original
/// row is untouched, so the swap stays reversible.
pub fn Fn(One: &Type) -> Type {
	let mut Out = Type {
		Contract: One.Contract.clone(),

		Digest: String::new(),

		From: One.To.clone(),

		ID: format!("{}~rollback", One.ID),

		State: String::from("Rollback"),

		To: One.From.clone(),

		Verification: One.Verification.clone(),
	};

	Out.Digest = Digest_For::Fn(&Out);

	Out
}

use super::*;
