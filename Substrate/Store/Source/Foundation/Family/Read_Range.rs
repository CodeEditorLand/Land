//! # LibraryStore::Foundation::Family::Read_Range: read the rows of one table whose key lies in the inclusive range `Start..=End` from the active transaction or else a read scope's or read-only snapshot

/// Read the rows of one table whose key lies in the inclusive range
/// `Start..=End`, from the active transaction when there is one else from a
/// read scope's snapshot or a read-only snapshot. The caller sorts or filters
/// as needed.
pub fn Fn<T: DeserializeOwned>(
	Store: &Path,

	At: TableDefinition<'static, &'static str, &'static [u8]>,

	Start: &str,

	End: &str,
) -> Result<Vec<T>, String> {
	let mut Out: Vec<T> = Vec::new();

	if Active.with(|Cell| Cell.borrow().is_some()) {
		Active.with(|Cell| {
			let Borrow = Cell.borrow();

			let Some(Write) = Borrow.as_ref() else {
				return Err(String::from("active transaction unavailable"));
			};

			if let Ok(Table) = Write.open_table(At) {
				for Each in S!((Table
					.range(Start..=End)) |> Text)?
				{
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
				for Each in S!((Table
					.range(Start..=End)) |> Text)?
				{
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

	Ok(Out)
}

use super::*;
