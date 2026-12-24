//! # LibraryStore::Build::Model::States

/// Render the States projection: each machine's states and which are terminal.
pub fn Fn(
	Element:&str,

	Revision:&str,

	Rows:&[crate::Lifecycle::Machine::Type],
) -> String {
	let mut Names:Vec<String> =
		Rows.iter().map(|Each| Each.Machine.clone()).collect();

	Names.sort();

	Names.dedup();

	let mut Table:Vec<Vec<String>> = Vec::new();

	for Machine in Names {
		let States = crate::Lifecycle::Machine::States::Fn(Rows, &Machine);

		let Count = Rows.iter().filter(|Each| Each.Machine == Machine).count();

		for State in States {
			let Has_Out = Rows
				.iter()
				.any(|Each| Each.Machine == Machine && Each.From == State);

			let Kind = if Has_Out { "state" } else { "terminal" };

			Table.push(vec![
				Machine.clone(),
				State,
				Kind.to_string(),
				Count.to_string(),
			]);
		}
	}

	Projective::Render::Render::Fn(
		Element,
		"States",
		Revision,
		&["Machine", "State", "Kind", "Transition"],
		&Table,
	)
}

use super::*;
