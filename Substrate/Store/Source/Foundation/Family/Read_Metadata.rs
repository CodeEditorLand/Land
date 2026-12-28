//! # LibraryStore::Foundation::Family::Read_Metadata

/// Read one `Metadata` table value by key: from the active transaction when
/// there is one (a check running inside a reducer sees its uncommitted
/// writes), else from a read-only snapshot.
pub fn Fn(Store:&Path, Key:&str) -> Result<Option<Vec<u8>>, String> {

	if Active.with(|Cell| Cell.borrow().is_some()) {
		return Active.with(|Cell| {
			let Borrow = Cell.borrow();

			let Some(Write) = Borrow.as_ref() else {
				return Err(String::from("active transaction unavailable"));
			};

			let Table = S!(Try(Write.open_table(
				Tabular::Storage::Table::Foundation::Identity::Metadata::Const
			)))?;

			let Value = S!((Table.get(Key)) |> Text)?;

			Ok(Value.map(|Each| Each.value().to_vec()))
		});
	}

	if !Store.is_file() {
		return Ok(None);
	}

	let Inner = Tabular::Storage::Open::Access::Read::Fn(Store)?;

	let Read = S!(Try(Inner.begin_read()))?;

	let Ok(Table) = Read.open_table(
		Tabular::Storage::Table::Foundation::Identity::Metadata::Const,
	) else {
		return Ok(None);
	};

	let Value = S!((Table.get(Key)) |> Text)?;

	Ok(Value.map(|Each| Each.value().to_vec()))
}

use super::*;
