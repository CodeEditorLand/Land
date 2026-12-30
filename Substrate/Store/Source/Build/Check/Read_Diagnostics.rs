//! # LibraryStore::Build::Check::Read_Diagnostics

pub fn Fn(Store:&Path) -> Result<Vec<Diagnostic::Struct>, String> {

	let mut Out:Vec<Diagnostic::Struct> = Tabular::Storage::Row::Parse::Fn(
		crate::Foundation::Family::Snapshot::Rows(
			Store,

			Table::Structure::Fault::Diagnostic::Const,
		)?,

		|Key, Bytes| {
			S!(Spanned(
				serde_json::from_slice(Bytes),

				"diagnostic `{}`: {}",

				Key
			))
		},
	)?;

	Out.sort_by(|A, B| A.Key().cmp(&B.Key()));

	Ok(Out)
}

use super::*;
