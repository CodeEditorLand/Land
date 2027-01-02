//! # LibraryStore::Foundation::Family::Count_Rows: number of rows in one family table from redb's stored row count, without decoding a row

/// Number of rows in one family table from redb's stored row count, without
/// decoding a row. Transaction-aware like `Read_Rows`: inside an active
/// transaction the count includes uncommitted writes; outside it, the active
/// read scope's snapshot or a read-only snapshot answers.
pub fn Fn(
	Store: &Path,

	At: TableDefinition<'static, &'static str, &'static [u8]>,
) -> Result<usize, String> {
	if Active.with(|Cell| Cell.borrow().is_some()) {
		return Active.with(|Cell| {
			let Borrow = Cell.borrow();

			let Some(Write) = Borrow.as_ref() else {
				return Err(String::from("active transaction unavailable"));
			};

			let Table = S!(Try(Write.open_table(At)))?;

			Ok(S!(Try(Table.len()))? as usize)
		});
	}

	Snapshot::With_Read(Store, |Read| {
		let Ok(Table) = Read.open_table(At) else {
			return Ok(0);
		};

		Ok(S!(Try(Table.len()))? as usize)
	})
}

use redb::ReadableTableMetadata;

use super::*;
