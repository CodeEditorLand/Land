//! # LibraryStore::Foundation::Family::Clear_Events: clear every event table written in the active transaction: event rows are visible to hooks and reducers inside the transaction and gone at commit

/// Clear every event table written in the active transaction: event rows are
/// visible to hooks and reducers inside the transaction and gone at commit.
pub(super) fn Fn(Write: &redb::WriteTransaction) -> Result<(), String> {
	let Events: Vec<TableDefinition<'static, &'static str, &'static [u8]>> =
		Pending_Events.with(|Cell| Cell.borrow_mut().drain(..).collect());

	for At in Events {
		let mut Table = S!(Try(Write.open_table(At)))?;

		S!((Table.retain(|_, _| false)) |> Text)?;
	}

	Ok(())
}

use super::*;
