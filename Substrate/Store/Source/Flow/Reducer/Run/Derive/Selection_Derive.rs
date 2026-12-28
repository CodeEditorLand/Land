//! # LibraryStore::Flow::Reducer::Run::Derive::Selection_Derive: derive the active selection and record the reduction
//!
//! ## Contract
//!
//! - `Fn(<Store>) -> Result<String, String>`: reads the `Active` constraint row
//!   (refuses when absent), derives the selection from it, the compositions and
//!   the capabilities, writes the single row, digests `ID|Composition|Host` and
//!   appends a `Reduction` row.
//!
//! ## Limits
//!
//! - Runs inside the caller's transaction (`Family::Txn`).

/// Derive the active selection and record the reduction.
pub fn Fn(Store:&Path) -> Result<String, String> {

	let Wanted = crate::Contract::Constraint::Read(Store)?
		.into_iter()
		.find(|Each| Each.ID == "Active")
		.ok_or_else(|| {
			String::from(
				"no `Active` constraint row: seed \
				 Constraint::Defaults()",
			)
		})?;

	let Compositions = crate::Contract::Composition::Read(Store)?;

	let Capabilities = crate::Contract::Capability::Read(Store)?;

	let Row = crate::Contract::Selection::Derive::Fn(
		&Wanted,

		&Compositions,

		&Capabilities,
	)?;

	crate::Contract::Selection::Write(Store, &[Row.clone()])?;

	let Digest =
		Operational::Seal::Digest::Fn(&[&Row.ID, &Row.Composition, &Row.Host]);

	Ok(format!(
		"reduce Selection::Derive -> {} for {}, reduction {:?}",

		Row.Composition,

		Row.Host,

		crate::Flow::Reduction::Append::Fn(
			Store,

			"Selection::Derive",

			&Digest,

			&[]
		)?
	))
}

use std::path::Path;
