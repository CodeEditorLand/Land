//! # LibraryStore::Foundation::Family::Read_Row: read one row by key: a direct lookup, not a full table read

/// Read one row by key: a direct lookup, not a full table read.
/// Transaction-aware like `Read_Rows`: inside an active transaction the row
/// includes uncommitted writes; outside it, the active read scope's snapshot or
/// a read-only snapshot answers.
pub fn Fn<T: DeserializeOwned>(
	Store: &Path,

	At: TableDefinition<'static, &'static str, &'static [u8]>,

	Key: &str,
) -> Result<Option<T>, String> {
	if Active.with(|Cell| Cell.borrow().is_some()) {
		return Active.with(|Cell| {
			let Borrow = Cell.borrow();

			let Some(Write) = Borrow.as_ref() else {
				return Err(String::from("active transaction unavailable"));
			};

			let Table = S!(Try(Write.open_table(At)))?;

			let Some(Bytes) = S!(Try(Table.get(Key)))? else {
				return Ok(None);
			};

			let Row: T =
				crate::Foundation::Family::Codec::Decode(Bytes.value())
					.map_err(|Problem| format!("row `{Key}`: {Problem}"))?;

			Ok(Some(Row))
		});
	}

	Snapshot::With_Read(Store, |Read| {
		let Ok(Table) = Read.open_table(At) else {
			return Ok(None);
		};

		let Some(Bytes) = S!(Try(Table.get(Key)))? else {
			return Ok(None);
		};

		let Row: T = crate::Foundation::Family::Codec::Decode(Bytes.value())
			.map_err(|Problem| format!("row `{Key}`: {Problem}"))?;

		Ok(Some(Row))
	})
}

use super::*;
