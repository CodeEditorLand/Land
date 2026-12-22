//! # Store::Reducer::Run::Capability_Derive: derive Capability rows and record the reduction
//!
//! ## Contract
//!
//! - `Fn(<Store>) -> Result<String, String>`: derives `Capability` rows,
//!   writes them, digests `ID|Feature|Tree` and appends a `Reduction` row;
//!   returns the summary.
//!
//! ## Limits
//!
//! - Runs inside the caller's transaction (`Family::Txn`).

use std::path::Path;

/// Derive Capability rows and record the reduction.
pub fn Fn(Store:&Path) -> Result<String, String> {
	let Rows = crate::Capability::Derive(Store)?;

	crate::Capability::Write(Store, &Rows)?;

	let Digest = Projective::File::Digest_Of(
		&Rows
			.iter()
			.map(|Each| {
				format!(
					"{}|{}|{}",
					Each.ID, Each.Feature, Each.Tree
				)
			})
			.collect::<Vec<_>>()
			.join(";"),
	);

	let Seq = crate::Reduction::Append(
		Store,
		"Capability::Derive",
		&Digest,
		&[],
	)?;

	Ok(format!(
		"derive Capability::Derive -> {} capability(ies), \
		 reduction {:?}",
		Rows.len(),
		Seq
	))
}
