//! # LibraryStore::Flow::Reducer::Run::Derive::Tree_Derive: derive Tree rows and record the reduction
//!
//! ## Contract
//!
//! - `Fn(<Store>) -> Result<String, String>`: derives `Tree` rows, writes them,
//!   digests `ID|Element|Services` and appends a `Reduction` row; returns the
//!   summary.
//!
//! ## Limits
//!
//! - Runs inside the caller's transaction (`Family::Txn`).

/// Derive Tree rows and record the reduction.
pub fn Fn(Store:&Path) -> Result<String, String> {

	let Rows = crate::Knowledge::Tree::Derive::Fn(Store)?;

	crate::Knowledge::Tree::Write(Store, &Rows)?;

	let Digest = Projective::File::Digest_Of::Fn(
		&Rows
			.iter()
			.map(|Each| {
				format!("{}|{}|{}", Each.ID, Each.Element, Each.Services)
			})
			.collect::<Vec<_>>()
			.join(";"),
	);

	Ok(format!(
		"derive Tree::Derive -> {} tree(s), reduction {:?}",

		Rows.len(),

		crate::Flow::Reduction::Append::Fn(
			Store,

			"Tree::Derive",

			&Digest,

			&[]
		)?
	))
}

use std::path::Path;
