//! # LibraryStore::Build::Migration::Drift: every public family whose stored projection schema differs from its current `SCHEMA`, as `(Family, Stored, Current)`

/// Every public family whose stored projection schema differs from its
/// current `SCHEMA`, as `(Family, Stored, Current)`.
pub fn Fn(Store: &Path) -> Result<Vec<(String, String, String)>, String> {
	let mut Out: Vec<(String, String, String)> = Vec::new();

	for Each in crate::Foundation::Family::Public::Fn() {
		let Some(Projection) = Each.Projection() else {
			continue;
		};

		let Stored =
			S!(Let_Some(Stored_Schema::Fn(Store, &Projection)?, Stored, {
				continue;
			}));

		let Schema = Each.Schema();

		if Stored != Schema {
			Out.push((Each.Name(), Stored, Schema));
		}
	}

	Ok(Out)
}

use super::*;
