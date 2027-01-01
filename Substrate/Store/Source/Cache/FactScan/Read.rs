//! # LibraryStore::Cache::FactScan::Read: stateless read of one cached record
//!
//! ## Contract
//!
//! - `Fn(<Configuration>, <Key>) -> Option<Record::Envelope>`: opens the cache
//!   database read-only, reads the content-addressed key and decodes the typed
//!   record envelope; an absent database, missing table, missing key, corrupt
//!   value or foreign identity is `None`.
//! - `MUST` never create the database or directory.
//!
//! ## Limits
//!
//! - A scan that performs many reads shares one `Session` instead of calling
//!   this stateless leaf per record.

/// Read and decode one cache record, or miss on any failure.
pub fn Fn(
	Configuration: &Hosted::FactScan::Configuration::FactScanConfigurationRow,

	Key: &str,
) -> Option<super::Record::Envelope> {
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

	let Bytes = super::Record::Record_Bytes(Value.value())?;

	super::Record::Decode(Bytes, Key)
}

use redb::{ReadableDatabase, ReadableTable};
