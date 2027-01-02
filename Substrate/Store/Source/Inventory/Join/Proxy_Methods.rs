//! # LibraryStore::Inventory::Join::Proxy_Methods: one surface per method of every proxy's resolved interface declaration

/// One surface per method of every proxy's resolved interface declaration.
pub fn Fn(
	Proxies: &[Proxy::Type],

	Schemas: &[Schema::Type],
) -> Vec<Surface::Type> {
	let mut Out: Vec<Surface::Type> = Vec::new();

	let Plane = String::from("Proxy");

	let Mechanism = String::from("proxy-method");

	for Each in Proxies {
		if Each.Interface.is_empty() {
			continue;
		}

		let Decl = S!(Let_Some(
			Schemas.iter().find(|One| {
				One.ID == Each.Interface
					|| One.Name == Each.Interface
					|| One.ID.ends_with(&format!("#{}", Each.Interface))
			}),
			Decl,
			{
				continue;
			}
		));

		for Member in &Decl.Members {
			if Member.Kind != "method" && Member.Kind != "call" {
				continue;
			}

			let Key = Each.ID.clone();

			let Method = Member.Name.clone();

			Out.push(Surface::Type {
				Derivation: String::from("join:proxy-schema"),

				ID: Surface::ID_Of::Fn(&Plane, &Mechanism, &Key, &Method),

				Key,

				Mechanism: Mechanism.clone(),

				Method,

				Owner: String::new(),

				Plane: Plane.clone(),

				Provider: String::from("Unknown"),

				Signature: Member.Signature.clone(),

				Source: format!("{}:{}", Each.Module, Each.Line.unwrap_or(0)),

				Status: String::from("Derived"),
			});
		}
	}

	Out.sort_by(|A, B| A.ID.cmp(&B.ID));

	Out
}

use super::*;
