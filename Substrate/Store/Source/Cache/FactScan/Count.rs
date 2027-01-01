//! # LibraryStore::Cache::FactScan::Count: how many records the cache holds
//!
//! ## Contract
//!
//! - `Fn(<Configuration>) -> Result<usize, String>`: opens the cache database
//!   read-only and returns the number of stored records; an absent database or
//!   table is `Ok(0)` and creates nothing.
//!
//! ## Limits
//!
//! - Counts rows, not bytes; the byte budget is enforced by `Prune`.

/// Count the records of the cache database.
pub fn Fn(
	Configuration:&Hosted::FactScan::Configuration::FactScanConfigurationRow,
) -> Result<usize, String> {

	let Path = super::Path::Fn(Configuration);

	if !Path.is_file() {
		return Ok(0);
	}

	let Database = Tabular::Storage::Open::Access::Read::Fn(&Path)?;

	let Read = Database
		.begin_read()
		.map_err(|Why| format!("cache begin read: {Why}"))?;

	let Table = match Read
		.open_table(Tabular::Storage::Table::Cache::FactScan::Const)

	{
		Ok(Table) => Table,

		Err(redb::TableError::TableDoesNotExist(_)) => return Ok(0),

		Err(Why) => return Err(format!("cache open table: {Why}")),
	};

	Table
		.len()
		.map(|Count| Count as usize)
		.map_err(|Why| format!("cache count: {Why}"))
}

use redb::{ReadableDatabase, ReadableTableMetadata};
