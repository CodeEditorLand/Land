//! # LibraryStore::Flow::Reducer::Run::Reduce::Key_Collect: collect keys and record the reduction
//!
//! ## Contract
//!
//! - `Fn(<Store>) -> Result<String, String>`: collects keys, writes them,
//!   digests the key ids and appends a `Reduction` row; reports the key and
//!   family counts.
//!
//! ## Limits
//!
//! - Runs inside the caller's transaction (`Family::Txn`).

/// Collect keys and record the reduction.
pub fn Fn(Store:&Path) -> Result<String, String> {

	let Rows = crate::Inventory::Key::Collect(Store)?;

	crate::Inventory::Key::Write(Store, &Rows)?;

	let Families:BBTreeSet<&str> =
		Rows.iter().map(|Each| Each.Family.as_str()).collect();

	let Digest = Projective::File::Digest_Of::Fn(
		&Rows.iter().map(|Each| Each.Key()).collect::<Vec<_>>().join(";"),
	);

	Ok(format!(
		"derive Key::Collect -> {} key(s) in {} families, \
		 reduction {:?}",
		Rows.len(),

		Families.len(),

		crate::Flow::Reduction::Append::Fn(
			Store,

			"Key::Collect",

			&Digest,

			&[]
		)?
	))
}

use std::path::Path;

use bbtree::unsync::BBTreeSet;
