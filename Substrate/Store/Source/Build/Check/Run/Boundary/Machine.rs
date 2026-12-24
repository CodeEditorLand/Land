//! # LibraryStore::Build::Check::Run::Boundary::Machine: machines have transitions, an initial state and a terminal state
//!
//! ## Contract
//!
//! - `Fn(<Store>) -> Result<Vec<Diagnostic>, String>`: reports
//!   `Every_StateFamily_Has_A_Machine` for a machine-derived `StateFamily` row
//!   naming a machine with no transitions, and `Machine_Terminal_States` for a
//!   machine with no initial state or no terminal state.
//!
//! ## Limits
//!
//! - Reads the `Machine` and `StateFamily` rows.

/// Machines have transitions, an initial state and a terminal state.
pub fn Fn(Store:&Path) -> Result<Vec<Diagnostic>, String> {
	let mut Out:Vec<Diagnostic> = Vec::new();

	// Every StateFamily derived from a machine names a machine that has
	// transitions.
	let Machines = S!(crate::Lifecycle::Machine::Read(Store) |> Default);

	for Each in S!(crate::Lifecycle::StateFamily::Read(Store) |> Default) {
		if Each.Module != "Machine::Defaults" {
			continue;
		}

		if !Machines.iter().any(|One| One.Machine == Each.Name) {
			Out.push(One(
				"Every_StateFamily_Has_A_Machine",
				&Each.Name,
				"Error",
				"machine-derived state family names a machine with no \
				 transitions",
			));
		}
	}

	let mut Families:BBTreeMap<String, Vec<&crate::Lifecycle::Machine::Type>> =
		BBTreeMap::new();

	for One in &Machines {
		Families.entry(One.Machine.clone()).or_default().push(One);
	}

	for (Name, Rows) in &Families {
		let mut Froms:bbtree::unsync::BBTreeSet<&str> =
			bbtree::unsync::BBTreeSet::new();

		let mut Tos:bbtree::unsync::BBTreeSet<&str> =
			bbtree::unsync::BBTreeSet::new();

		for One in Rows {
			Froms.insert(One.From.as_str());

			Tos.insert(One.To.as_str());
		}

		let Initial = Tos.iter().any(|Each| !Froms.contains(Each));

		if !Initial {
			Out.push(One(
				"Machine_Terminal_States",
				Name,
				"Error",
				"machine has no initial state (every state has an outgoing \
				 transition)",
			));
		}

		let Terminal = Tos.iter().any(|Each| !Froms.contains(Each));

		if !Terminal {
			Out.push(One(
				"Machine_Terminal_States",
				Name,
				"Error",
				"machine has no terminal state (every state has an outgoing \
				 transition)",
			));
		}
	}

	Ok(Out)
}

use std::path::Path;

use bbtree::unsync::BBTreeMap;

use super::super::super::Diagnostic::Struct as Diagnostic;
use super::super::super::One::Fn as One;
