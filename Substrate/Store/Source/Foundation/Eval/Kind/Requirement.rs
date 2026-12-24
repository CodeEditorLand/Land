//! # LibraryStore::Foundation::Eval::Kind::Requirement: evaluate a Requirement key
//!
//! ## Contract
//!
//! - `Fn(<Store>, <Key>) -> Result<String, String>`: prints the `Requirement`
//!   row whose key equals `Key` (element, status, predicate, subject, gate), or
//!   `eval: requirement ... is absent`.
//!
//! ## Limits
//!
//! - Reads the `Requirement` rows only.

/// Evaluate a Requirement key.
pub fn Fn(Store:&Path, Key:&str) -> Result<String, String> {
	let mut Out = Hosted::Text::Builder::Struct::New();

	let Row = crate::Projection::Requirement::Read(Store)?;

	match Row.iter().find(|Each| Each.Key() == Key) {
		Some(One) => {
			Out.Text("Requirement ");

			Out.Text(&One.Key());

			Out.Text(" element=");

			Out.Text(&One.Element);

			Out.Text(" status=");

			Out.Text(&One.Status);

			Out.Text(" predicate=");

			Out.Text(&One.Predicate);

			Out.Text(" subject=");

			Out.Text(&One.Subject);

			Out.Text(" gate=");

			Out.Text(&One.Gate);
		},

		None => {
			Out.Text("eval: requirement `");

			Out.Text(Key);

			Out.Text("` is absent");
		},
	}

	Ok(Out.Finish())
}

use std::path::Path;
