//! # LibraryStore::Foundation::Eval::Feature: evaluate a Feature key with provenance
//!
//! ## Contract
//!
//! - `Fn(<Store>, <ID>) -> Result<Value, String>`: evaluates the `Feature` key
//!   `ID` through its reducer and returns the text, the input table digests and
//!   the producing reducer.
//!
//! ## Limits
//!
//! - Reads the store; the reducer runs in memory.

/// Evaluate one Feature key with provenance.
pub fn Fn(Store:&Path, ID:&str) -> Result<Value, String> {

	let Rows = crate::Contract::Feature::Derive::Fn(Store)?;

	let Row = Rows
		.into_iter()
		.find(|Each| Each.ID == ID)
		.ok_or_else(|| format!("eval: feature `{ID}` is absent"))?;

	let Text = format!(
		"Feature {} element={} capability={} reducer={} macro={} \
		 checks={} rails={} type={}",
		Row.ID,

		Row.Element,

		Row.Capability,

		Row.Reducer,

		Row.Macro,

		Row.Checks.join(","),

		Row.Rails.join(","),

		Row.Type
	);

	let Inputs = vec![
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
		By:String::from("Feature::Derive"),

		Digest:Projective::File::Digest_Of::Fn(&Text),

		Inputs,

		Text,
	})
}

use std::path::Path;

use super::Value;
