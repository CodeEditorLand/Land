//! # LibraryStore::Foundation::Family::Write_Metadata

/// Write one metadata row (`Metadata/<...>`), inside the active transaction
/// when one exists, otherwise in its own committed transaction.
pub fn Fn(
	Store:&Path,

	Key:&str,

	Value:&serde_json::Value,
) -> Result<(), String> {

	let Bytes = S!(Try(serde_json::to_vec(Value)))?;

	if Active.with(|Cell| Cell.borrow().is_some()) {
		return Active.with(|Cell| {
			let Borrow = Cell.borrow();

			let Some(Write) = Borrow.as_ref() else {
				return Err(String::from("active transaction unavailable"));
			};

			let mut Table = S!(Try(Write.open_table(
				Tabular::Storage::Table::Foundation::Identity::Metadata::Const
			)))?;

			S!(Try(Table.insert(Key, Bytes.as_slice())))?;

			Ok(())
		});
	}

	let DB = Tabular::Storage::Open::Access::Write::Fn(Store)?;

	let Write = S!(Try(DB.begin_write()))?;

	{
		let mut Table = S!(Try(Write.open_table(
			Tabular::Storage::Table::Foundation::Identity::Metadata::Const
		)))?;

		S!(Try(Table.insert(Key, Bytes.as_slice())))?;
	}

	S!(Try(Write.commit()))?;

	Ok(())
}

use super::*;
