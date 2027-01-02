//! # LibraryStore::Runtime::Publish::Forget: remove one artefact record, if the store holds it

/// Remove one artefact record, if the store holds it.
///
/// Used when a fact moves from a file to a table: the record named a file that
/// no longer exists, and leaving it would make `Poll` verify a path that is
/// gone.
pub fn Fn(Store: &Path, Element: &str, Kind: &str) -> Result<bool, String> {
	if !Store.is_file() {
		return Ok(false);
	}

	let Inner = Tabular::Storage::Open::Access::Write::Fn(Store)?;

	let Write = S!(Try(Inner.begin_write()))?;

	let Removed = {
		let mut At = S!(Try(
			Write.open_table(Table::Structure::Record::Artefact::Const)
		))?;

		let Key = super::Key::Fn(Element, Kind);

		// The guard borrows the table and is declared after it, so it is
		// dropped before the table - a tail-expression temporary would outlive
		// it.
		let Guard = S!(Try(At.remove(Key.as_str())))?;

		Guard.is_some()
	};

	S!(Try(Write.commit()))?;

	Ok(Removed)
}

use super::*;
