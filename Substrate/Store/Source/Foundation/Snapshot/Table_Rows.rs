//! # LibraryStore::Foundation::Snapshot::Table_Rows

/// Parse every row of one table from an already-open read transaction.
pub(super) fn Fn<T:serde::de::DeserializeOwned + Send>(
	Read:&redb::ReadTransaction,

	At:redb::TableDefinition<'static, &'static str, &'static [u8]>,

	Name:&str,
) -> Result<Vec<T>, String> {
	let Row = Tabular::Storage::Row::Bytes::Fn(Read, At)?;

	Tabular::Storage::Row::Parse::Fn(Row, |Key, Bytes| {
		serde_json::from_slice(Bytes)
			.map_err(|Problem| format!("{Name} `{Key}`: {Problem}"))
	})
}

use super::*;
