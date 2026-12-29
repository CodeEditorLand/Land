//! # LibraryStore::Foundation::Eval::Rail: evaluate a Rail key with provenance
//!
//! ## Contract
//!
//! - `Fn(<Store>, <ID>) -> Result<Value, String>`: evaluates the `Rail` key
//!   `ID` through its reducer and returns the text, the input table digests and
//!   the producing reducer.
//!
//! ## Limits
//!
//! - Reads the store; the reducer runs in memory.

/// Evaluate one Rail key with provenance.
pub fn Fn(Store:&Path, ID:&str) -> Result<Value, String> {
	let Capabilities = S!(crate::Contract::Capability::Read(Store) |> Default);

	let Compositions = S!(crate::Contract::Composition::Read(Store) |> Default);

	let Routes = S!(crate::Contract::Route::Read(Store) |> Default);

	let Active = crate::Contract::Selection::Active::Fn(Store)?.Composition;

	let Existing = S!(crate::Flow::Rail::Read(Store) |> Default);

	let (Rows, _) = crate::Flow::Rail::Reduce::Fn(
		&Capabilities,
		&Compositions,
		&Routes,
		&Active,
		&Existing,
	)?;

	let Row = Rows
		.into_iter()
		.find(|Each| Each.ID == ID)
		.ok_or_else(|| format!("eval: rail `{ID}` is absent"))?;

	let Text = format!(
		"Rail {} state={} seq={} digest={}",
		Row.ID, Row.State, Row.Seq, Row.Digest
	);

	let Inputs = {
		let Snapshot = crate::Foundation::Family::Snapshot::Fn(Store)?;

		vec![
			(
				String::from("Capability"),
				Snapshot.Digest("Capability")?,
			),
			(
				String::from("Composition"),
				Snapshot.Digest("Composition")?,
			),
			(String::from("Route"), Snapshot.Digest("Route")?),
			(
				String::from("Selection"),
				Snapshot.Digest("Selection")?,
			),
		]
	};

	Ok(Value {
		By:String::from("Rail::Reduce"),

		Digest:Projective::File::Digest_Of::Fn(&Text),

		Inputs,

		Text,
	})
}

use std::path::Path;

use super::Value;
