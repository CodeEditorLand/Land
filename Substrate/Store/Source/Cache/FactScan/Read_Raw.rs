//! # LibraryStore::Cache::FactScan::Read_Raw: stored bytes of one cache record
//!
//! ## Contract
//!
//! - `Fn(<Configuration>, <Key>) -> Option<Vec<u8>>`: opens the cache database
//!   read-only and returns the stored record bytes without decoding; an absent
//!   database, table, key or truncated value is `None`.
//! - `MUST` never create the database or directory.
//!
//! ## Limits
//!
//! - The low-level repair and negative-control primitive; typed consumers use
//!   `Read` / `Session::Read`.

/// Read the stored record bytes for one key, without decoding.
pub fn Fn(
	Configuration: &Hosted::FactScan::Configuration::FactScanConfigurationRow,

	Key: &str,
) -> Option<Vec<u8>> {
	let Path = super::Path::Fn(Configuration);

	if !Path.is_file() {
		return None;
	}

	let Database = Tabular::Storage::Open::Access::Read::Fn(&Path).ok()?;

	let Read = Database.begin_read().ok()?;

	let Table = Read
		.open_table(Tabular::Storage::Table::Cache::FactScan::Const)
		.ok()?;

	let Value = Table.get(Key).ok()??;

	super::Record::Record_Bytes(Value.value()).map(|Bytes| Bytes.to_vec())
}

use redb::{ReadableDatabase, ReadableTable};
