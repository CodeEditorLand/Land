//! # LibraryStore::Eval::Rail: evaluate a Rail key with provenance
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

use std::path::Path;

use super::Value;

/// Evaluate one Rail key with provenance.
pub fn Fn(Store:&Path, ID:&str) -> Result<Value, String> {

	let Capabilities = S!(crate::Capability::Read(Store) |> Default);

	let Compositions = S!(crate::Composition::Read(Store) |> Default);

	let Routes = S!(crate::Route::Read(Store) |> Default);

	let Active = crate::Selection::Active(Store)?.Composition;

	let Existing = S!(crate::Rail::Read(Store) |> Default);

	let (Rows, _) = crate::Rail::Reduce(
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

	let Inputs = vec![
		(
			String::from("Capability"),

			crate::Family::Table_Digest(Store, "Capability")?,
		),

		(
			String::from("Composition"),

			crate::Family::Table_Digest(Store, "Composition")?,
		),

		(String::from("Route"), crate::Family::Table_Digest(Store, "Route")?),

		(
			String::from("Selection"),

			crate::Family::Table_Digest(Store, "Selection")?,
		),
	];

	Ok(Value {
		By:String::from("Rail::Reduce"),

		Digest:Projective::File::Digest_Of(&Text),

		Inputs,

		Text,
	})
}
