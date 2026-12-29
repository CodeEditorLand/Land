//! # LibraryStore::Foundation::Family::Snapshot: one read transaction for many family lookups
//!
//! ## Contract
//!
//! - `Fn(<Store>) -> Result<Type, String>` MUST open the store read-only once
//!   and hold one read transaction for every family table.
//! - `Digest(<Name>)` MUST compute the family's canonical table digest by
//!   streaming the table in key order, without materializing its rows.
//! - `Count(<Name>)` MUST answer redb's stored row count without decoding any
//!   row; `Keys(<Name>)` MUST return the stored keys in key order without
//!   decoding any value; `Stored_Digest(<Name>)` MUST read
//!   `Metadata/<Name>/digest`.
//! - An unknown family name MUST be refused; an absent family table MUST read
//!   as digest `""`, count `0` and no keys.
//!
//! ## Limits
//!
//! - Read-only snapshot of committed rows; it does not join an active write
//!   transaction (`Table_Digest`, `Count_Rows`, `Read_Keys` and `Read_Row`
//!   remain transaction-aware for callers inside `Family::Txn`).
//! - One snapshot per read unit; drop it before opening a write transaction.

/// A single-open read snapshot over every declared family table.
pub struct Type {
	// Keeps the database's transaction tracker alive beside the read
	// transaction.
	_Database:redb::ReadOnlyDatabase,

	Read:redb::ReadTransaction,

	Tables:std::collections::BTreeMap<
		String,
		TableDefinition<'static, &'static str, &'static [u8]>,
	>,
}

/// Open the store read-only once and index every declared family table.
pub fn Fn(Store:&Path) -> Result<Type, String> {
	let Database = Tabular::Storage::Open::Access::Read::Fn(Store)?;

	let Read = Database
		.begin_read()
		.map_err(|Problem| format!("begin family snapshot read: {Problem}"))?;

	let mut Tables = std::collections::BTreeMap::new();

	for One in All::Fn() {
		Tables.insert(One.Name.to_string(), One.Table);
	}

	Ok(Type { _Database:Database, Read, Tables })
}

impl Type {
	fn Table(
		&self,

		Name:&str,
	) -> Result<TableDefinition<'static, &'static str, &'static [u8]>, String>
	{
		self.Tables
			.get(Name)
			.copied()
			.ok_or_else(|| format!("unknown family '{Name}'"))
	}

	/// The canonical digest of one family's table (empty when the table is
	/// absent), computed in one streaming pass without copying rows.
	pub fn Digest(&self, Name:&str) -> Result<String, String> {
		let At = self.Table(Name)?;

		match self.Read.open_table(At) {
			Ok(Table) => Table_Digest::From_Table(&Table),

			Err(redb::TableError::TableDoesNotExist(_)) => Ok(String::new()),

			Err(Problem) => {
				Err(format!("open family table `{Name}`: {Problem}"))
			},
		}
	}

	/// How many rows one family table holds, without decoding a row.
	pub fn Count(&self, Name:&str) -> Result<usize, String> {
		let At = self.Table(Name)?;

		match self.Read.open_table(At) {
			Ok(Table) => Ok(Table
				.len()
				.map_err(|Problem| {
					format!("count family table `{Name}`: {Problem}")
				})? as usize),

			Err(redb::TableError::TableDoesNotExist(_)) => Ok(0),

			Err(Problem) => {
				Err(format!("open family table `{Name}`: {Problem}"))
			},
		}
	}

	/// Every stored key of one family table in key order, without decoding any
	/// row.
	pub fn Keys(&self, Name:&str) -> Result<Vec<String>, String> {
		let At = self.Table(Name)?;

		let Table = match self.Read.open_table(At) {
			Ok(Table) => Table,

			Err(redb::TableError::TableDoesNotExist(_)) => {
				return Ok(Vec::new());
			},

			Err(Problem) => {
				return Err(format!("open family table `{Name}`: {Problem}"));
			},
		};

		let mut Out:Vec<String> =
			Vec::with_capacity(Table.len().unwrap_or(0) as usize);

		for Each in Table.iter().map_err(|Problem| {
			format!("iterate family table `{Name}`: {Problem}")
		})? {
			let (Key, _) = Each.map_err(|Problem| {
				format!("read family table `{Name}`: {Problem}")
			})?;

			Out.push(Key.value().to_string());
		}

		Ok(Out)
	}

	/// The digest recorded in `Metadata/<Name>/digest`, if any.
	pub fn Stored_Digest(&self, Name:&str) -> Result<Option<String>, String> {
		let Meta = match self.Read.open_table(
			Tabular::Storage::Table::Foundation::Identity::Metadata::Const,
		) {
			Ok(Meta) => Meta,

			Err(redb::TableError::TableDoesNotExist(_)) => {
				return Ok(None);
			},

			Err(Problem) => {
				return Err(format!("open Metadata table: {Problem}"));
			},
		};

		Stored_Digest::Of(&Meta, Name)
	}
}

use redb::ReadableTableMetadata;

use super::*;
