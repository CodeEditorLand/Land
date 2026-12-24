//! # LibraryStore::Flow::Reducer::Run::Derive::Feature_Derive: derive Feature rows and report the holes
//!
//! ## Contract
//!
//! - `Fn(<Store>) -> Result<String, String>`: derives `Feature` rows, writes
//!   them, counts the rows with an empty `Type` as holes, digests
//!   `ID|Element|Type` and appends a `Reduction` row.
//!
//! ## Limits
//!
//! - Runs inside the caller's transaction (`Family::Txn`).

use std::path::Path;

/// Derive Feature rows and report the holes.
pub fn Fn(Store:&Path) -> Result<String, String> {
	let Rows = crate::Contract::Feature::Derive::Fn(Store)?;

	crate::Contract::Feature::Write(Store, &Rows)?;

	let Holes:Vec<&str> = S!(
		Rows
			|> Iterate
			|> Filtered(|Each| Each.Type.is_empty())
			|> Map(|Each| Each.ID.as_str())
			|> Collect
	);

	let Digest = Projective::File::Digest_Of::Fn(
		&Rows
			.iter()
			.map(|Each| format!("{}|{}|{}", Each.ID, Each.Element, Each.Type))
			.collect::<Vec<_>>()
			.join(";"),
	);

	let Seq = crate::Flow::Reduction::Append::Fn(Store, "Feature::Derive", &Digest, &[])?;

	Ok(format!(
		"derive Feature::Derive -> {} feature(s), {} hole(s) \
		 [{}], reduction {:?}",
		Rows.len(),
		Holes.len(),
		Holes.join(", "),
		Seq
	))
}
