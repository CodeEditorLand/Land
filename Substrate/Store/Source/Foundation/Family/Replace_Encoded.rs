//! # LibraryStore::Foundation::Family::Replace_Encoded: replace one table's rows with encoded rows in the active transaction or its own, touching only changed rows and removing keys the write no longer owns

/// Replace one table's rows with the encoded rows inside the active
/// transaction (or a transaction of its own), touching only changed rows:
/// rows whose stored bytes already equal the encoded bytes are left untouched,
/// keys the write no longer owns are removed, and only changed rows are
/// inserted. Returns the number of rows inserted or replaced (the changed
/// rows), not the size of the incoming row set; a stale row is removed without
/// being counted as an insert.
pub fn Fn(
	Store: &Path,

	At: TableDefinition<'static, &'static str, &'static [u8]>,

	Encoded: &[(String, Vec<u8>)],
) -> Result<usize, String> {
	crate::Foundation::Family::Txn_Write::Fn(Store, |_Write| {
		let No_Owners: Option<bbtree::unsync::BBTreeSet<String>> = None;

		let (_, Written) =
			Write_Active::Fn(At, Encoded, &No_Owners, None, false, None)?;

		Ok(Written)
	})
}

use super::*;
