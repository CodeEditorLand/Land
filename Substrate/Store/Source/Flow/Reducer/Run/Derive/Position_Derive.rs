//! # LibraryStore::Flow::Reducer::Run::Derive::Position_Derive: derive Position rows and record the reduction
//!
//! ## Contract
//!
//! - `Fn(<Store>) -> Result<String, String>`: derives `Position` rows, writes
//!   them, digests `Family|Discovered|Implemented|Gap` and appends a
//!   `Reduction` row; returns the summary.
//!
//! ## Limits
//!
//! - Runs inside the caller's transaction (`Family::Txn`).

/// Derive Position rows and record the reduction.
pub fn Fn(Store:&Path) -> Result<String, String> {

	let Rows = crate::Lifecycle::Position::Derive::Fn(Store)?;

	crate::Lifecycle::Position::Write(Store, &Rows)?;

	let Digest = Projective::File::Digest_Of::Fn(
		&Rows
			.iter()
			.map(|Each| {
				format!(
					"{}|{}|{}|{}",

					Each.Family, Each.Discovered, Each.Implemented, Each.Gap
				)
			})
			.collect::<Vec<_>>()
			.join(";"),
	);

	Ok(format!(
		"derive Position::Derive -> {} family(ies), reduction {:?}",

		Rows.len(),

		crate::Flow::Reduction::Append::Fn(
			Store,

			"Position::Derive",

			&Digest,

			&[]
		)?
	))
}

use std::path::Path;
