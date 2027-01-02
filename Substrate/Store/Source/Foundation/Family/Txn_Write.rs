//! # LibraryStore::Foundation::Family::Txn_Write: run `Work` with this thread's active write transaction, opening one when none is active (the transaction commits when `Work` returns `Ok`)

/// Run `Work` with this thread's active write transaction, opening one when
/// none is active (the transaction commits when `Work` returns `Ok`).
///
/// Use this for a write that may run top-level or inside a reducer's
/// transaction (`Family::Txn`): opening a second `Database` on the same file
/// in the same process is refused by redb even though this thread already
/// holds the transaction, so the held handle is reused instead.
pub fn Fn<T>(
	Store: &Path,

	Work: impl FnOnce(&redb::WriteTransaction) -> Result<T, String>,
) -> Result<T, String> {
	Txn::Fn(Store, || {
		Active.with(|Cell| {
			let Borrow = Cell.borrow();

			Work(
				Borrow.as_ref().ok_or_else(|| {
					String::from("write outside a transaction")
				})?,
			)
		})
	})
}

use super::*;
