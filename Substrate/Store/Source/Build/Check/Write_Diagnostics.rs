//! # LibraryStore::Build::Check::Write_Diagnostics

pub fn Fn(Store:&Path, Rows:&[Diagnostic::Struct]) -> Result<usize, String> {

	// Encode before the transaction opens, then write through
	// `Family::Txn_Write`: `Check::Run` is a reducer arm of `Cascade::Run`, so
	// this runs inside the cascade's transaction and must reuse the held handle
	// instead of opening a second `Database` on the same file in the same
	// process.
	let Encoded:Vec<(String, Vec<u8>)> = Rows
		.iter()
		.map(|Each| {
			let Bytes = S!(Try(serde_json::to_vec(Each)))?;

			Ok((Each.Key(), Bytes))
		})
		.collect::<Result<Vec<_>, String>>()?;

	crate::Foundation::Family::Txn_Write::Fn(Store, |Write| {
		let mut At = S!(Try(
			Write.open_table(Table::Structure::Fault::Diagnostic::Const)
		))?;

		let Keys:Vec<String> = S!(Keyed(At))?;

		for Key in Keys {
			S!(Try(At.remove(Key.as_str())))?;
		}

		for (Key, Bytes) in &Encoded {
			S!(Try(At.insert(Key.as_str(), Bytes.as_slice())))?;
		}

		Ok(Encoded.len())
	})
}

use super::*;
