//! # LibraryStore::Foundation::Eval::Kind::Reducer: evaluate a Reducer key
//!
//! ## Contract
//!
//! - `Fn(<Store>, <ID>) -> Result<String, String>`: prints the `Reducer` row
//!   with that id (element, kind, reads, writes), or `eval: reducer ... is
//!   absent`.
//!
//! ## Limits
//!
//! - Reads the `Reducer` rows only.

/// Evaluate a Reducer key.
pub fn Fn(Store:&Path, ID:&str) -> Result<String, String> {
	let mut Out = Hosted::Text::Builder::Struct::New();

	let Row = crate::Flow::Reducer::Read(Store)?;

	match Row.iter().find(|Each| Each.ID == ID) {
		Some(One) => {
			Out.Text("Reducer ");

			Out.Text(&One.ID);

			Out.Text(" element=");

			Out.Text(&One.Element);

			Out.Text(" kind=");

			Out.Text(&One.Kind);

			Out.Text(" reads=");

			Out.Text(&One.Reads.join(","));

			Out.Text(" writes=");

			Out.Text(&One.Writes.join(","));
		},

		None => {
			Out.Text("eval: reducer `");

			Out.Text(ID);

			Out.Text("` is absent");
		},
	}

	Ok(Out.Finish())
}

use std::path::Path;
