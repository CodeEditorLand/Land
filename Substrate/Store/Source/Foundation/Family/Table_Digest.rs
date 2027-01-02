//! # LibraryStore::Foundation::Family::Table_Digest: the canonical digest of one family's stored table (empty when the family has no rows or no such family exists), streamed in key order

/// The canonical digest of one family's stored table (empty when the family
/// has no rows or no such family exists), streamed in key order without
/// materializing the rows. Inside an active transaction the digest reads that
/// transaction's rows (including uncommitted writes); outside it, the active
/// read scope's snapshot or a read-only snapshot answers, matching `Read_Rows`.
pub fn Fn(Store: &Path, Name: &str) -> Result<String, String> {
	let Families = All::Fn();

	let One =
		S!(Let_Some(Families.iter().find(|Each| Each.Name() == Name), One, {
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

	Snapshot::With_Read(Store, |Read| {
		let Table = Compositional::Recover! {
			Result: Read.open_table(One.Table),

			Miss: return Ok(String::new()),
		};

		From_Table(&Table)
	})
}

/// The canonical digest of an already-open family table, streamed in the
/// table's key order through the shared `Hosted::Digest::Rows::Builder`: key,
/// NUL, value bytes and newline per row.
pub(super) fn From_Table<T: ReadableTable<&'static str, &'static [u8]>>(
	Table: &T,
) -> Result<String, String> {
	let mut Builder = Hosted::Digest::Rows::Builder::New();

	for Each in S!(Try(Table.iter()))? {
		let (Key, Value) = S!(Try(Each))?;

		Builder.Row(Key.value(), Value.value());
	}

	Ok(Builder.Finish())
}

use super::*;
