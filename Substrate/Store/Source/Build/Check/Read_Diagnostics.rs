//! # LibraryStore::Build::Check::Read_Diagnostics: read and decode the stored diagnostic rows, sorted by key

pub fn Fn(Store: &Path) -> Result<Vec<Diagnostic::CheckDiagnostic>, String> {
	let mut Out: Vec<Diagnostic::CheckDiagnostic> =
		Tabular::Storage::Row::Parse::Fn(
			crate::Foundation::Family::Snapshot::Rows(
				Store,
				Table::Structure::Fault::Diagnostic::Const,
			)?,
			|Key, Bytes| {
				S!(Spanned(
					crate::Foundation::Family::Codec::Decode(Bytes),
					"diagnostic `{}`: {}",
					Key
				))
			},
		)?;

	Out.sort_by(|A, B| A.Key().cmp(&B.Key()));

	Ok(Out)
}

use super::*;
