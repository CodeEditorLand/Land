//! # Store::Reducer::Run::Tree_Derive: derive Tree rows and record the reduction
//!
//! ## Contract
//!
//! - `Fn(<Store>) -> Result<String, String>`: derives `Tree` rows, writes
//!   them, digests `ID|Element|Services` and appends a `Reduction` row;
//!   returns the summary.
//!
//! ## Limits
//!
//! - Runs inside the caller's transaction (`Family::Txn`).

use std::path::Path;

/// Derive Tree rows and record the reduction.
pub fn Fn(Store:&Path) -> Result<String, String> {
	let Rows = crate::Tree::Derive(Store)?;

	crate::Tree::Write(Store, &Rows)?;

	let Digest = Projective::File::Digest_Of(
		&Rows
			.iter()
			.map(|Each| {
				format!(
					"{}|{}|{}",
					Each.ID, Each.Element, Each.Services
				)
			})
			.collect::<Vec<_>>()
			.join(";"),
	);

	let Seq = crate::Reduction::Append(
		Store,
		"Tree::Derive",
		&Digest,
		&[],
	)?;

	Ok(format!(
		"derive Tree::Derive -> {} tree(s), reduction {:?}",
		Rows.len(),
		Seq
	))
}
