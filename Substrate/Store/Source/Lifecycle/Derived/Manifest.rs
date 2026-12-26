//! # LibraryStore::Foundation::Eval::Manifest: evaluate a Manifest key with provenance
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

/// Evaluate one Manifest key with provenance.
pub fn Fn(Store:&Path, ID:&str) -> Result<Value, String> {

	let Compositions = crate::Contract::Composition::Read(Store)?;

	let Composition = Compositions
		.into_iter()
		.find(|Each| Each.ID == ID)
		.ok_or_else(|| format!("eval: composition `{ID}` is absent"))?;

	let Rails = S!(crate::Flow::Rail::Read(Store) |> Default);

	let Capabilities = S!(crate::Contract::Capability::Read(Store) |> Default);

	let Routes = S!(crate::Contract::Route::Read(Store) |> Default);

	let Row = crate::Build::Manifest::Derive_From_Rails::Fn(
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

			crate::Foundation::Family::Table_Digest::Fn(Store, "Composition")?,
		),

		(
			String::from("Rail"),

			super::Rows_Digest::Fn(&Rails, |Each| Each.ID.clone()),
		),

		(
			String::from("Capability"),

			crate::Foundation::Family::Table_Digest::Fn(Store, "Capability")?,
		),

		(
			String::from("Route"),

			crate::Foundation::Family::Table_Digest::Fn(Store, "Route")?,
		),
	];

	Ok(Value {
		By:String::from("Manifest::Derive_From_Rails"),

		Digest:Projective::File::Digest_Of::Fn(&Text),

		Inputs,

		Text,
	})
}

use std::path::Path;

use super::Value;
