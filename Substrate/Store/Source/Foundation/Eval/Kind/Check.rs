//! # LibraryStore::Foundation::Eval::Kind::Check: evaluate a Check key
//!
//! ## Contract
//!
//! - `Fn(<Store>, <ID>) -> Result<String, String>`: prints the `Check` row with
//!   that id (severity, subject, message), or `eval: check ... is absent`.
//!
//! ## Limits
//!
//! - Reads the `Check` rows only.

use std::path::Path;

/// Evaluate a Check key.
pub fn Fn(Store:&Path, ID:&str) -> Result<String, String> {
	let mut Out = Hosted::Text::Builder::Struct::New();

	let Row = crate::Build::Check::Read(Store)?;

	match Row.iter().find(|Each| Each.ID == ID) {
		Some(One) => {
			Out.Text("Check ");

			Out.Text(&One.ID);

			Out.Text(" severity=");

			Out.Text(&One.Severity);

			Out.Text(" subject=");

			Out.Text(&One.Subject);

			Out.Text(" message=");

			Out.Text(&One.Message);
		},

		None => {
			Out.Text("eval: check `");

			Out.Text(ID);

			Out.Text("` is absent");
		},
	}

	Ok(Out.Finish())
}
