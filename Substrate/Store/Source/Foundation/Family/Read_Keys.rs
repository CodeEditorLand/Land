//! # LibraryStore::Foundation::Family::Read_Keys: every stored key of one family table in key order, without decoding any row

/// Every stored key of one family table in key order, without decoding any
/// row. Transaction-aware like `Read_Rows`: inside an active transaction the
/// keys include uncommitted writes; outside it, the active read scope's
/// snapshot or a read-only snapshot answers.
pub fn Fn(
	Store: &Path,

	At: TableDefinition<'static, &'static str, &'static [u8]>,
) -> Result<Vec<String>, String> {
	let mut Out: Vec<String> = Vec::new();

	if Active.with(|Cell| Cell.borrow().is_some()) {
		Active.with(|Cell| {
			let Borrow = Cell.borrow();

			let Some(Write) = Borrow.as_ref() else {
				return Err(String::from("active transaction unavailable"));
			};

			let Table = S!(Try(Write.open_table(At)))?;

			Out.reserve(S!(Try(Table.len()))? as usize);

			for Each in S!(Try(Table.iter()))? {
				let (Key, _) = S!(Try(Each))?;

				Out.push(Key.value().to_string());
			}

			Ok::<(), String>(())
		})?;

		return Ok(Out);
	}

	Snapshot::With_Read(Store, |Read| {
		let mut Out: Vec<String> = Vec::new();

		let Ok(Table) = Read.open_table(At) else {
			return Ok(Out);
		};

		Out.reserve(S!(Try(Table.len()))? as usize);

		for Each in S!(Try(Table.iter()))? {
			let (Key, _) = S!(Try(Each))?;

			Out.push(Key.value().to_string());
		}

		Ok(Out)
	})
}

use redb::ReadableTableMetadata;

use super::*;
