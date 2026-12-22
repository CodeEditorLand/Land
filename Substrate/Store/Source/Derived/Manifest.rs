//! # LibraryStore::Eval::Manifest: evaluate a Manifest key with provenance
//!
//! ## Contract
//!
//! - `Fn(<Store>, <ID>) -> Result<Value, String>`: evaluates the `Manifest` key
//!   `ID` through its reducer and returns the text, the input table digests and
//!   the producing reducer.
//!
//! ## Limits
//!
//! - Reads the store; the reducer runs in memory.

use std::path::Path;

use super::Value;

/// Evaluate one Manifest key with provenance.
pub fn Fn(Store:&Path, ID:&str) -> Result<Value, String> {

	let Compositions = crate::Composition::Read(Store)?;

	let Composition = Compositions
		.into_iter()
		.find(|Each| Each.ID == ID)
		.ok_or_else(|| format!("eval: composition `{ID}` is absent"))?;

	let Rails = S!(crate::Rail::Read(Store) |> Default);

	let Capabilities = S!(crate::Capability::Read(Store) |> Default);

	let Routes = S!(crate::Route::Read(Store) |> Default);

	let Row = crate::Manifest::Derive_From_Rails(
		&Composition,

		&Rails,

		&Capabilities,

		&Routes,
	);

	let Text = format!(
		"Manifest {} included={} forbidden={}",

		Row.Composition,

		Row.Included.join(","),

		Row.Forbidden.join(",")
	);

	let Inputs = vec![
		(
			String::from("Composition"),

			crate::Family::Table_Digest(Store, "Composition")?,
		),

		(
			String::from("Rail"),

			super::Rows_Digest(&Rails, |Each| Each.ID.clone()),
		),

		(
			String::from("Capability"),

			crate::Family::Table_Digest(Store, "Capability")?,
		),

		(String::from("Route"), crate::Family::Table_Digest(Store, "Route")?),
	];

	Ok(Value {
		By:String::from("Manifest::Derive_From_Rails"),

		Digest:Projective::File::Digest_Of(&Text),

		Inputs,

		Text,
	})
}
