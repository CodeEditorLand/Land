//! # LibraryStore::Build::Migration::Drift

/// Every public family whose stored projection schema differs from its
/// current `SCHEMA`, as `(Family, Stored, Current)`.
pub fn Fn(Store:&Path) -> Result<Vec<(String, String, String)>, String> {

	let mut Out:Vec<(String, String, String)> = Vec::new();

	for Each in crate::Foundation::Family::Public::Fn() {
		let Projection = S!(Let_Some(Each.Projection, Projection, {
			continue;
		}));

		let Stored =
			S!(Let_Some(Stored_Schema::Fn(Store, Projection)?, Stored, {
				continue;
			}));

		if Stored != Each.Schema {
			Out.push((Each.Name.to_string(), Stored, Each.Schema.to_string()));
		}
	}

	Ok(Out)
}

use super::*;
