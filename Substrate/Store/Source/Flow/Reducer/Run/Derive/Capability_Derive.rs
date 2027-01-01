//! # LibraryStore::Flow::Reducer::Run::Derive::Capability_Derive: derive Capability rows and record the reduction
//!
//! ## Contract
//!
//! - `Fn(<Store>) -> Result<String, String>`: derives `Capability` rows, writes
//!   them, digests `ID|Feature|Tree` and appends a `Reduction` row; returns the
//!   summary.
//!
//! ## Limits
//!
//! - Runs inside the caller's transaction (`Family::Txn`).

/// Derive Capability rows and record the reduction.
pub fn Fn(Store:&Path) -> Result<String, String> {

	let Rows = crate::Contract::Capability::Derive::Fn(Store)?;

	crate::Contract::Capability::Write(Store, &Rows)?;

	let Digest = Projective::File::Digest_Of::Fn(
		&Rows
			.iter()
			.map(|Each| format!("{}|{}|{}", Each.ID, Each.Feature, Each.Tree))
			.collect::<Vec<_>>()
			.join(";"),
	);

	Ok(format!(
		"derive Capability::Derive -> {} capability(ies), \
		 reduction {:?}",
		Rows.len(),

		crate::Flow::Reduction::Append::Fn(
			Store,

			"Capability::Derive",

			&Digest,

			&[]
		)?
	))
}

use std::path::Path;
