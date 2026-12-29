//! # LibraryStore::Foundation::Family::Table_Digest

/// The canonical digest of one family's stored table (empty when the family
/// has no rows or no such family exists), streamed in key order without
/// materializing the rows. Inside an active transaction the digest reads that
/// transaction's rows (including uncommitted writes), matching `Read_Rows`.
pub fn Fn(Store:&Path, Name:&str) -> Result<String, String> {
	let Families = All::Fn();

	let One =
		S!(Let_Some(Families.iter().find(|Each| Each.Name == Name), One, {
			return Err(format!("unknown family '{Name}'"));
		}));

	if Active.with(|Cell| Cell.borrow().is_some()) {
		return Active.with(|Cell| {
			let Borrow = Cell.borrow();

			let Some(Write) = Borrow.as_ref() else {
				return Err(String::from("active transaction unavailable"));
			};

			let Table = S!(Try(Write.open_table(One.Table)))?;

			From_Table(&Table)
		});
	}

	let Inner = Tabular::Storage::Open::Access::Read::Fn(Store)?;

	let Read = S!(Try(Inner.begin_read()))?;

	let Table = Compositional::Recover! {
		Result: Read.open_table(One.Table),

		Miss: return Ok(String::new()),
	};

	From_Table(&Table)
}

/// The canonical digest of an already-open family table, streamed in the
/// table's key order: key, NUL, value bytes and newline per row.
pub(super) fn From_Table<T:ReadableTable<&'static str, &'static [u8]>>(
	Table:&T
) -> Result<String, String> {
	let mut Hasher = Hosted::Digest::Stream::Struct::New();

	for Each in S!(Try(Table.iter()))? {
		let (Key, Value) = S!(Try(Each))?;

		Hasher.Update(Key.value().as_bytes());

		Hasher.Update(&[0u8]);

		Hasher.Update(Value.value());

		Hasher.Update(&[b'\n']);
	}

	Ok(Hasher.Finish())
}

use super::*;
