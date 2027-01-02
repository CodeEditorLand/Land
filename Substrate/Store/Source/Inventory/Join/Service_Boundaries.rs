//! # LibraryStore::Inventory::Join::Service_Boundaries: one surface per boundary joined to its service

/// One surface per boundary joined to its service.
pub fn Fn(
	Boundaries: &[Boundary::Type],

	Services: &[Service::Type],
) -> Vec<Surface::Type> {
	let mut Out: Vec<Surface::Type> = Vec::new();

	let Plane = String::from("Boundary");

	let Mechanism = String::from("boundary");

	for Each in Boundaries {
		let Service = S!(Let_Some(
			Services.iter().find(|One| One.ID == Each.Service),
			Service,
			{
				continue;
			}
		));

		Out.push(Surface::Type {
			Derivation: String::from("join:service-boundary"),

			ID: Surface::ID_Of::Fn(&Plane, &Mechanism, &Each.Service, ""),

			Key: Each.Service.clone(),

			Mechanism: Mechanism.clone(),

			Method: String::new(),

			Owner: Service.Symbol.clone(),

			Plane: Plane.clone(),

			Provider: String::from("Unknown"),

			Signature: Each.Channels.join(","),

			Source: format!("{}:{}", Service.Module, Service.Line.unwrap_or(0)),

			Status: String::from("Derived"),
		});
	}

	Out.sort_by(|A, B| A.ID.cmp(&B.ID));

	Out
}

use super::*;
