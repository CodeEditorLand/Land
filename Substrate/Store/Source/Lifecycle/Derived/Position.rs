//! # LibraryStore::Foundation::Eval::Position: evaluate a Position key with provenance
//!
//! ## Contract
//!
//! - `Fn(<Store>, <ID>) -> Result<Value, String>`: evaluates the `Position` key
//!   `ID` through its reducer and returns the text, the input table digests and
//!   the producing reducer.
//!
//! ## Limits
//!
//! - Reads the store; the reducer runs in memory.

/// Evaluate one Position key with provenance.
pub fn Fn(Store:&Path, ID:&str) -> Result<Value, String> {
	let Rows = crate::Lifecycle::Position::Derive::Fn(Store)?;

	let Row = Rows
		.into_iter()
		.find(|Each| Each.Family == ID)
		.ok_or_else(|| format!("eval: position `{ID}` is absent"))?;

	let Text = format!(
		"Position {} family={} discovered={} modelled={} generated={} \
		 implemented={} gap={}",
		Row.Family,
		Row.Family,
		Row.Discovered,
		Row.Modelled,
		Row.Generated,
		Row.Implemented,
		Row.Gap
	);

	let Inputs = {
		let Snapshot = crate::Foundation::Family::Snapshot::Fn(Store)?;

		vec![(
			String::from("Family"),
			Snapshot.Digest("Position")?,
		)]
	};

	Ok(Value {
		By:String::from("Position::Derive"),

		Digest:Projective::File::Digest_Of::Fn(&Text),

		Inputs,

		Text,
	})
}

use std::path::Path;

use super::Value;
