//! # LibraryStore::Foundation::Family::Read_Rows

/// Read every row of a table, decoded and sorted by key. Inside an active
/// transaction the rows are read from that transaction (uncommitted writes are
/// visible to hooks); outside it, from a read-only snapshot.
pub fn Fn<T:DeserializeOwned>(
	Store:&Path,

	At:TableDefinition<'static, &'static str, &'static [u8]>,

	_Key:impl Fn(&T) -> String,
) -> Result<Vec<T>, String> {

	let mut Out:Vec<T> = Vec::new();

	if Active.with(|Cell| Cell.borrow().is_some()) {
		Active.with(|Cell| {
			let Borrow = Cell.borrow();

			let Write = Borrow.as_ref().unwrap();

			if let Ok(Table) = Write.open_table(At) {
				for Each in
					Table.iter().map_err(|Problem| format!("{Problem}"))?
				{
					let (RowKey, Bytes) =
						Each.map_err(|Problem| format!("{Problem}"))?;

					Out.push({
						let Eliminated:T = serde_json::from_slice(
							Bytes.value(),
						)
						.map_err(|Problem| {
							format!("row `{}`: {Problem}", RowKey.value())
						})?;

						Eliminated
					});
				}
			}

			Ok::<(), String>(())
		})?;
	} else {
		let Inner = Tabular::Storage::Open::Access::Read::Fn(Store)?;

		let Read = S!(Try(Inner.begin_read()))?;

		if let Ok(Table) = Read.open_table(At) {
			for Each in Table.iter().map_err(|Problem| format!("{Problem}"))? {
				let (RowKey, Bytes) =
					Each.map_err(|Problem| format!("{Problem}"))?;

				Out.push({
					let Eliminated:T = serde_json::from_slice(Bytes.value())
						.map_err(|Problem| {
							format!("row `{}`: {Problem}", RowKey.value())
						})?;

					Eliminated
				});
			}
		}
	}

	// Rows were written with `Key(row)` as the redb key, and redb iterates
	// string keys in lexicographic order, so the result is already sorted by
	// key. Sorting again recomputed and allocated two key strings per
	// comparison.

	Ok(Out)
}

use super::*;
