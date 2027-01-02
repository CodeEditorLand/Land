//! # LibraryStore::Inventory::Join::Command_Routes: one surface per route joined to the command it serves

/// One surface per route joined to the command it serves.
pub fn Fn(
	Routes: &[Route::Type],

	Commands: &[Command::Type],
) -> Vec<Surface::Type> {
	let mut Out: Vec<Surface::Type> = Vec::new();

	let Plane = String::from("Route");

	let Mechanism = String::from("route");

	for Each in Routes {
		let Command = S!(Let_Some(
			Commands.iter().find(|One| One.ID == Each.Command),
			Command,
			{
				continue;
			}
		));

		Out.push(Surface::Type {
			Derivation: String::from("join:command-route"),

			ID: Surface::ID_Of::Fn(&Plane, &Mechanism, &Each.Command, ""),

			Key: Each.Command.clone(),

			Mechanism: Mechanism.clone(),

			Method: String::new(),

			Owner: Each.Owner.clone(),

			Plane: Plane.clone(),

			Provider: String::from("Unknown"),

			Signature: Each.Handler.clone(),

			Source: format!("{}:{}", Command.Module, Command.Line.unwrap_or(0)),

			Status: String::from("Derived"),
		});
	}

	Out.sort_by(|A, B| A.ID.cmp(&B.ID));

	Out
}

use super::*;
