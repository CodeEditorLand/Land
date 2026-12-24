//! # LibraryStore::Foundation::Family::Has_Row

use super::*;

/// Whether one row exists in a table by key: a direct lookup, not a full read.
/// Transaction-aware like `Read_Rows`.
pub fn Fn(
	Store:&Path,

	At:TableDefinition<'static, &'static str, &'static [u8]>,

	Key:&str,
) -> Result<bool, String> {
	if Active.with(|Cell| Cell.borrow().is_some()) {
		return Active.with(|Cell| {
			let Borrow = Cell.borrow();

			let Write = Borrow.as_ref().unwrap();

			let Table = S!(Try(Write.open_table(At)))?;

			let Found = Table
				.get(Key)
				.map_err(|Problem| format!("{Problem}"))?
				.is_some();

			Ok(Found)
		});
	}

	if !Store.is_file() {
		return Ok(false);
	}

	let Inner = Tabular::Storage::Open::Access::Read::Fn(Store)?;

	let Read = S!(Try(Inner.begin_read()))?;

	let Ok(Table) = Read.open_table(At) else {
		return Ok(false);
	};

	let Found =
		Table.get(Key).map_err(|Problem| format!("{Problem}"))?.is_some();

	Ok(Found)
}
