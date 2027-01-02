//! # LibraryStore::Build::Check::Write_Diagnostics: `Fn(<Store>, <Rows>) -> Result<usize, String>`: replaces the `Diagnostic` table with `Rows`, touching only changed rows and returning their count
//!
//! ## Contract
//!
//! - `Fn(<Store>, <Rows>) -> Result<usize, String>`: replaces the `Diagnostic`
//!   table with `Rows` inside the active transaction (or a transaction of its
//!   own), inserting only rows whose stored bytes differ and removing only keys
//!   the rows no longer own; returns the number of rows inserted or replaced
//!   (the changed rows), not the size of the incoming row set.
//! - An unchanged rewrite MUST write zero rows.
//!
//! ## Limits
//!
//! - Encode before the transaction opens; the write joins the held handle when
//!   a reducer already owns the transaction.

pub fn Fn(
	Store: &Path,

	Rows: &[Diagnostic::CheckDiagnostic],
) -> Result<usize, String> {
	// Encode before the transaction opens, then replace through the shared
	// encoded-row owner: `Check::Run` is a reducer arm of `Cascade::Run`, so
	// this runs inside the cascade's transaction and must reuse the held handle
	// instead of opening a second `Database` on the same file in the same
	// process.
	let Encoded: Vec<(String, Vec<u8>)> = Rows
		.iter()
		.map(|Each| {
			let Bytes = S!(Try(crate::Foundation::Family::Codec::Encode(
				&Each.Key(),
				Each
			)))?;

			Ok((Each.Key(), Bytes))
		})
		.collect::<Result<Vec<_>, String>>()?;

	crate::Foundation::Family::Replace_Encoded::Fn(
		Store,
		Table::Structure::Fault::Diagnostic::Const,
		&Encoded,
	)
}

use super::*;
