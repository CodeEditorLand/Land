//! # LibraryStore::Workflow::Port::Lifecycle: derive the procedure's state machine from the port's hooks: `Idle` enters the first hook's state, hooks chain in order, and every state retires

/// Derive the procedure's state machine from the port's hooks: `Idle` enters
/// the first hook's state, the hooks chain in order, the last loops back to the
/// first (`settle` then `begin`), and every state retires to `Retired`.
pub fn Fn(Port: &Type) -> Vec<crate::Lifecycle::Machine::Type> {
	let mut Out: Vec<crate::Lifecycle::Machine::Type> = Vec::new();

	let Hooks: Vec<String> = Port
		.Hooks
		.iter()
		.filter(|Each| Each.as_str() != "retire")
		.cloned()
		.collect();

	if Hooks.is_empty() {
		return Out;
	}

	let First = Cap::Fn(&Hooks[0]);

	Out.push(crate::Lifecycle::Machine::Type {
		Event: Hooks[0].clone(),

		From: String::from("Idle"),

		Guard: format!("hook:{}", Hooks[0]),

		Machine: Port.Lifecycle.clone(),

		To: First.clone(),
	});

	for I in 0..Hooks.len() {
		let From = Cap::Fn(&Hooks[I]);

		let (Event, To) = if I + 1 < Hooks.len() {
			(Hooks[I + 1].clone(), Cap::Fn(&Hooks[I + 1]))
		} else {
			(Hooks[0].clone(), First.clone())
		};

		Out.push(crate::Lifecycle::Machine::Type {
			Event: Event.clone(),

			From,

			Guard: format!("hook:{Event}"),

			Machine: Port.Lifecycle.clone(),

			To,
		});
	}

	if Port.Hooks.iter().any(|Each| Each == "retire") {
		let mut Sources: Vec<String> = vec![String::from("Idle")];

		for Hook in &Hooks {
			Sources.push(Cap::Fn(Hook));
		}

		for Source in Sources {
			Out.push(crate::Lifecycle::Machine::Type {
				Event: String::from("retire"),

				From: Source,

				Guard: String::from("hook:retire"),

				Machine: Port.Lifecycle.clone(),

				To: String::from("Retired"),
			});
		}
	}

	Out
}

use super::*;
