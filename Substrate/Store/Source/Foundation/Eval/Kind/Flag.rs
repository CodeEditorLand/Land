//! # LibraryStore::Foundation::Eval::Kind::Flag: evaluate a Flag key
//!
//! ## Contract
//!
//! - `Fn(<Store>, <ID>) -> Result<String, String>`: prints the subscriptions
//!   whose detail equals the flag `ID` with their consumer and detail.
//!
//! ## Limits
//!
//! - Reads the `Subscription` rows only.

/// Evaluate a Flag key.
pub fn Fn(Store: &Path, ID: &str) -> Result<String, String> {
	let mut Out = Hosted::Text::Builder::TextBuilderRow::New();

	let Row = S!(crate::Projection::Subscription::Read(Store) |> Default);

	let Hits: Vec<_> = Row.iter().filter(|Each| Each.Detail == ID).collect();

	Out.Text("Flag ");

	Out.Text(ID);

	Out.Text(" subscription(s)=");

	Out.Text(&Hits.len().to_string());

	for Each in Hits {
		Out.Char('\n');

		Out.Text("  consumer=");

		Out.Text(&Each.Consumer);

		Out.Text(" detail=");

		Out.Text(&Each.Detail);
	}

	Ok(Out.Finish())
}

use std::path::Path;
