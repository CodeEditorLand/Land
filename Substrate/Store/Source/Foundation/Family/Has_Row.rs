//! # LibraryStore::Foundation::Family::Has_Row: whether one row exists in a table by key: a direct lookup, not a full read

/// Whether one row exists in a table by key: a direct lookup, not a full read.
/// Transaction-aware like `Read_Rows`; outside a transaction the active read
/// scope's snapshot or a read-only snapshot answers.
pub fn Fn(
	Store: &Path,

	At: TableDefinition<'static, &'static str, &'static [u8]>,

	Key: &str,
) -> Result<bool, String> {
	if Active.with(|Cell| Cell.borrow().is_some()) {
		return Active.with(|Cell| {
			let Borrow = Cell.borrow();

			let Some(Write) = Borrow.as_ref() else {
				return Err(String::from("active transaction unavailable"));
			};

			let Table = S!(Try(Write.open_table(At)))?;

			Ok(S!((Table
				.get(Key)) |> Text)?
			.is_some())
		});
	}

	if !Store.is_file() {
		return Ok(false);
	}

	Snapshot::With_Read(Store, |Read| {
		let Ok(Table) = Read.open_table(At) else {
			return Ok(false);
		};

		Ok(S!((Table.get(Key)) |> Text)?.is_some())
	})
}

use super::*;
