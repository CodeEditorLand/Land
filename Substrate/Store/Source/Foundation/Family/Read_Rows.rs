//! # LibraryStore::Foundation::Family::Read_Rows: read every row of a table, decoded and sorted by key

/// Read every row of a table, decoded and sorted by key. Inside an active
/// transaction the rows are read from that transaction (uncommitted writes are
/// visible to hooks); outside it, from the active read scope's snapshot or a
/// read-only snapshot. The output vector reserves redb's stored row count
/// first, so a large table materializes without repeated growth copies.
pub fn Fn<T: DeserializeOwned>(
	Store: &Path,

	At: TableDefinition<'static, &'static str, &'static [u8]>,

	_Key: impl Fn(&T) -> String,
) -> Result<Vec<T>, String> {
	let mut Out: Vec<T> = Vec::new();

	if Active.with(|Cell| Cell.borrow().is_some()) {
		Active.with(|Cell| {
			let Borrow = Cell.borrow();

			let Some(Write) = Borrow.as_ref() else {
				return Err(String::from("active transaction unavailable"));
			};

			if let Ok(Table) = Write.open_table(At) {
				Out.reserve(Table.len().unwrap_or(0) as usize);

				for Each in S!((Table.iter()) |> Text)? {
					let (RowKey, Bytes) = S!((Each) |> Text)?;

					Out.push({
						let Eliminated: T =
							crate::Foundation::Family::Codec::Decode(
								Bytes.value(),
							)
							.map_err(
								|Problem| {
									format!(
										"row `{}`: {Problem}",
										RowKey.value()
									)
								},
							)?;

						Eliminated
					});
				}
			}

			Ok::<(), String>(())
		})?;
	} else {
		Snapshot::With_Read(Store, |Read| {
			if let Ok(Table) = Read.open_table(At) {
				Out.reserve(Table.len().unwrap_or(0) as usize);

				for Each in S!((Table.iter()) |> Text)? {
					let (RowKey, Bytes) = S!((Each) |> Text)?;

					Out.push({
						let Eliminated: T =
							crate::Foundation::Family::Codec::Decode(
								Bytes.value(),
							)
							.map_err(
								|Problem| {
									format!(
										"row `{}`: {Problem}",
										RowKey.value()
									)
								},
							)?;

						Eliminated
					});
				}
			}

			Ok(())
		})?;
	}

	// Rows were written with `Key(row)` as the redb key, and redb iterates
	// string keys in lexicographic order, so the result is already sorted by
	// key. Sorting again recomputed and allocated two key strings per
	// comparison.

	Ok(Out)
}

use redb::ReadableTableMetadata;

use super::*;
