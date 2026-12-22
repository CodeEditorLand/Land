//! # LibraryStore::Check::Run::Schema_Migration_Safe: every stored projection schema matches its family
//!
//! ## Contract
//!
//! - `Fn(<Store>) -> Result<Vec<Diagnostic>, String>`: reports
//!   `Schema_Migration_Safe` for every stored projection schema that differs
//!   from its family's current `SCHEMA`, subject `Schema/<Family>`.
//!
//! ## Limits
//!
//! - Reads the store only; the fix is a migration or a schema bump.

use std::path::Path;

use super::super::{Diagnostic, One};

/// Every stored projection schema matches its family.
pub fn Fn(Store:&Path) -> Result<Vec<Diagnostic>, String> {

	let mut Out:Vec<Diagnostic> = Vec::new();

	// Schema drift: a stored projection whose schema no longer matches the
	// family's current SCHEMA is a migration that has not been written.
	for (Family, Stored, Current) in crate::Migration::Drift(Store)? {
		Out.push(One(
			"Schema_Migration_Safe",

			&format!("Schema/{Family}"),

			"Error",

			&format!(
				"stored schema `{Stored}` != current `{Current}`; write a \
				 migration or bump the schema"
			),
		));
	}

	Ok(Out)
}
