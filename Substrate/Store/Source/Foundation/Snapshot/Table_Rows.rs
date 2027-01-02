//! # LibraryStore::Foundation::Snapshot::Table_Rows: parse every row of one table from an already-open read transaction

/// Parse every row of one table from an already-open read transaction.
pub(super) fn Fn<T: serde::de::DeserializeOwned + Send>(
	Read: &redb::ReadTransaction,

	At: redb::TableDefinition<'static, &'static str, &'static [u8]>,

	Name: &str,
) -> Result<Vec<T>, String> {
	Tabular::Storage::Row::Parse::Fn(
		Tabular::Storage::Row::Bytes::Fn(Read, At)?,
		|Key, Bytes| {
			crate::Foundation::Family::Codec::Decode(Bytes)
				.map_err(|Problem| format!("{Name} `{Key}`: {Problem}"))
		},
	)
}

use super::*;
