//! # LibraryStore::Knowledge::Change::Normalise

/// Rewrite every stored row in the current shape (drops legacy fields from the
/// stored JSON; the key stays `Path@After`).
pub fn Fn(Store:&Path) -> Result<usize, String> {

	let Row = Read(Store)?;

	let Inner = Tabular::Storage::Open::Access::Write::Fn(Store)?;

	let Write = S!(Try(Inner.begin_write()))?;

	{
		let mut At =
			S!(Try(Write.open_table(Table::Contract::Command::Change::Const)))?;

		let Keys:Vec<String> = S!(Keyed(At))?;

		for Key in Keys {
			S!(Try(At.remove(Key.as_str())))?;
		}

		for One in &Row {
			let Bytes = S!(Try(serde_json::to_vec(One)))?;

			S!(Try(At.insert(One.Key().as_str(), Bytes.as_slice())))?;
		}
	}

	S!(Try(Write.commit()))?;

	Ok(Row.len())
}

use super::*;
