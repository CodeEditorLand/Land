//! # LibraryStore::Build::Check::Run::Procedure::Every_Port_Has_A_Lifecycle: every port's lifecycle machine uses only the port's hooks
//!
//! ## Contract
//!
//! - `Fn(<Store>) -> Result<Vec<Diagnostic>, String>`: requires each port's
//!   lifecycle machine to exist and use only the port's hooks as events;
//!   reports `Every_Port_Has_A_Lifecycle`.
//!
//! ## Limits
//!
//! - Reads the `Port` and `Machine` rows.

use std::path::Path;

use super::super::super::Diagnostic::Struct as Diagnostic;
use super::super::super::One::Fn as One;

/// Every port's lifecycle machine uses only the port's hooks.
pub fn Fn(Store:&Path) -> Result<Vec<Diagnostic>, String> {
	let mut Out:Vec<Diagnostic> = Vec::new();

	// A port is a stable lifecycle contract: the machine attached to it must
	// exist and may use only the port's hooks as events.
	let All_Machines = S!(crate::Lifecycle::Machine::Read(Store) |> Default);

	for Port in S!(crate::Workflow::Port::Read(Store) |> Default) {
		let Attached:Vec<&crate::Lifecycle::Machine::Type> = All_Machines
			.iter()
			.filter(|Each| Each.Machine == Port.Lifecycle)
			.collect();

		if Attached.is_empty() {
			Out.push(One(
				"Every_Port_Has_A_Lifecycle",
				&Port.ID,
				"Error",
				"port names a machine with no transitions in the Machine table",
			));

			continue;
		}

		for Each in Attached {
			if !Port.Hooks.iter().any(|Hook| Hook == &Each.Event) {
				Out.push(One(
					"Every_Port_Has_A_Lifecycle",
					&Port.ID,
					"Error",
					&format!(
						"machine `{}` uses event `{}` that is not a port hook",
						Port.Lifecycle, Each.Event
					),
				));
			}
		}
	}

	Ok(Out)
}
