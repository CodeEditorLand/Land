//! # Store::Reducer::Run::Selection_Derive: derive the active selection and record the reduction
//!
//! ## Contract
//!
//! - `Fn(<Store>) -> Result<String, String>`: reads the `Active` constraint
//!   row (refuses when absent), derives the selection from it, the
//!   compositions and the capabilities, writes the single row, digests
//!   `ID|Composition|Host` and appends a `Reduction` row.
//!
//! ## Limits
//!
//! - Runs inside the caller's transaction (`Family::Txn`).

use std::path::Path;

/// Derive the active selection and record the reduction.
pub fn Fn(Store:&Path) -> Result<String, String> {
	let Wanted = crate::Constraint::Read(Store)?
		.into_iter()
		.find(|Each| Each.ID == "Active")
		.ok_or_else(|| {
			String::from(
				"no `Active` constraint row: seed \
				 Constraint::Defaults()",
			)
		})?;

	let Compositions = crate::Composition::Read(Store)?;

	let Capabilities = crate::Capability::Read(Store)?;

	let Row = crate::Selection::Derive(
		&Wanted,
		&Compositions,
		&Capabilities,
	)?;

	crate::Selection::Write(Store, &[Row.clone()])?;

	let Digest = Operational::Seal::Digest(&[
		&Row.ID,
		&Row.Composition,
		&Row.Host,
	]);

	let Seq = crate::Reduction::Append(
		Store,
		"Selection::Derive",
		&Digest,
		&[],
	)?;

	Ok(format!(
		"reduce Selection::Derive -> {} for {}, reduction {:?}",
		Row.Composition, Row.Host, Seq
	))
}
