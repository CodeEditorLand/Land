//! # LibraryStore::Foundation::Family::Write_Metadata: write one metadata row (`Metadata/<...>`), inside the active transaction when one exists, otherwise in its own committed transaction

/// Write one metadata row (`Metadata/<...>`), inside the active transaction
/// when one exists, otherwise in its own committed transaction. The row is
/// skipped when the stored bytes already equal the encoded bytes.
pub fn Fn(
	Store: &Path,

	Key: &str,

	Value: &serde_json::Value,
) -> Result<(), String> {
	let Bytes = S!(Try(crate::Foundation::Metadata::Encode(Key, Value)))?;

	if Active.with(|Cell| Cell.borrow().is_some()) {
		return Active.with(|Cell| {
			let Borrow = Cell.borrow();

			let Some(Write) = Borrow.as_ref() else {
				return Err(String::from("active transaction unavailable"));
			};

			let mut Table = S!(Try(Write.open_table(
				Tabular::Storage::Table::Foundation::Identity::Metadata::Const
			)))?;

			let Unchanged = match S!(Try(Table.get(Key)))? {
				Some(Existing) => Existing.value() == Bytes.as_slice(),

				None => false,
			};

			if !Unchanged {
				S!(Try(Table.insert(Key, Bytes.as_slice())))?;
			}

			Ok(())
		});
	}

	if Store.is_file() {
		let Inner = Tabular::Storage::Open::Access::Read::Fn(Store)?;

		let Read = S!(Try(Inner.begin_read()))?;

		if let Ok(Table) = Read.open_table(
			Tabular::Storage::Table::Foundation::Identity::Metadata::Const,
		) {
			if let Some(Existing) = S!(Try(Table.get(Key)))? {
				if Existing.value() == Bytes.as_slice() {
					return Ok(());
				}
			}
		}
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
