//! # LibraryStore::Foundation::Family::Read_Range

/// Read the rows of one table whose key lies in the inclusive range
/// `Start..=End`, from the active transaction when there is one else from a
/// read-only snapshot. The caller sorts or filters as needed.
pub fn Fn<T:DeserializeOwned>(
	Store:&Path,

	At:TableDefinition<'static, &'static str, &'static [u8]>,

	Start:&str,

	End:&str,
) -> Result<Vec<T>, String> {

	let mut Out:Vec<T> = Vec::new();

	if Active.with(|Cell| Cell.borrow().is_some()) {
		Active.with(|Cell| {
			let Borrow = Cell.borrow();

			let Write = Borrow.as_ref().unwrap();

			if let Ok(Table) = Write.open_table(At) {
				for Each in Table
					.range(Start..=End)
					.map_err(|Problem| format!("{Problem}"))?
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
			for Each in Table
				.range(Start..=End)
				.map_err(|Problem| format!("{Problem}"))?
			{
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

	Ok(Out)
}

use super::*;
