//! # LibraryStore::Foundation::Family::Write_Encoded: write encoded rows into one table inside the active transaction, or in a transaction of its own when none is active

/// Write encoded rows into one table inside the active transaction, or in a
/// transaction of its own when none is active.
///
/// This is an upsert that keeps other keys; `Replace_Encoded` is the
/// replacing counterpart that removes keys the rows no longer own.
///
/// A caller already inside `Family::Txn` must use this instead of
/// `Tabular::Storage::Open::Access::Write::Fn`: redb refuses a second open of
/// the same store even inside the process that holds it.
pub fn Fn(
	Store: &Path,

	At: TableDefinition<'static, &'static str, &'static [u8]>,

	Encoded: &[(String, Vec<u8>)],
) -> Result<usize, String> {
	if !In_Txn::Fn() {
		let Inner = Tabular::Storage::Open::Access::Write::Fn(Store)?;

		let Write = S!(Try(Inner.begin_write()))?;

		{
			let mut Table = S!(Try(Write.open_table(At)))?;

			for (Key, Bytes) in Encoded {
				S!(Try(Table.insert(Key.as_str(), Bytes.as_slice())))?;
			}
		}

		S!(Try(Write.commit()))?;

		return Ok(Encoded.len());
	}

	Active.with(|Cell| {
		let Borrow = Cell.borrow();

		let Write = Borrow
			.as_ref()
			.ok_or_else(|| String::from("write outside a transaction"))?;

		let mut Table = S!(Try(Write.open_table(At)))?;

		for (Key, Bytes) in Encoded {
			S!(Try(Table.insert(Key.as_str(), Bytes.as_slice())))?;
		}

		Ok(Encoded.len())
	})
}

use super::*;
