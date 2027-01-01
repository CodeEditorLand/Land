//! # LibraryStore::Cache::FactScan::Keys: every stored content-addressed key
//!
//! ## Contract
//!
//! - `Fn(<Configuration>) -> Result<Vec<String>, String>`: opens the cache
//!   database read-only and returns every stored record key in redb key order;
//!   an absent database or table is `Ok(Vec::new())` and creates nothing.
//!
//! ## Limits
//!
//! - Lists keys only; record bytes stay behind `Read_Raw` / `Read`.

/// Every stored content-addressed record key.
pub fn Fn(
	Configuration: &Hosted::FactScan::Configuration::FactScanConfigurationRow,
) -> Result<Vec<String>, String> {
	let Path = super::Path::Fn(Configuration);

	if !Path.is_file() {
		return Ok(Vec::new());
	}

	let Database = Tabular::Storage::Open::Access::Read::Fn(&Path)?;

	let Read = Database
		.begin_read()
		.map_err(|Why| format!("cache begin read: {Why}"))?;

	let Table = match Read
		.open_table(Tabular::Storage::Table::Cache::FactScan::Const)
	{
		Ok(Table) => Table,

		Err(redb::TableError::TableDoesNotExist(_)) => return Ok(Vec::new()),

		Err(Why) => return Err(format!("cache open table: {Why}")),
	};

	let mut Keys: Vec<String> = Vec::new();

	for Each in Table.iter().map_err(|Why| format!("cache iterate: {Why}"))? {
		let (Key, _) =
			Each.map_err(|Why| format!("cache iterate row: {Why}"))?;

		Keys.push(Key.value().to_string());
	}

	Ok(Keys)
}

use redb::{ReadableDatabase, ReadableTable};
