//! # LibraryStore::Cache::FactScan::Session: the single held writer of one scan
//!
//! ## Contract
//!
//! - `Struct` holds the one `Tabular::Storage::Open::Access::Write::Fn` handle
//!   of the cache database for the lifetime of one scan; `Open` creates the
//!   configured cache directory and database when absent and refuses an empty
//!   directory.
//! - `Read<Payload>(Key)` opens a redb read transaction on the held handle,
//!   reads the content-addressed key and decodes the record envelope; any
//!   missing table, missing key or corrupt/foreign record is `None`.
//! - `Write<Payload>(Record)` validates the record's schema and key, encodes
//!   it once, returns `Ok(false)` when the stored record bytes already equal
//!   the encoding, otherwise stores the timestamp-prefixed bytes in one redb
//!   write transaction and returns `Ok(true)`.
//! - `Read_Raw(Key)` returns the stored record bytes without decoding;
//!   `Write_Raw(Key, Bytes)` stores raw record bytes through the same atomic
//!   path (healing and repair controls). Both are the low-level primitives the
//!   typed `Read`/`Write` build on.
//! - `Prune(Max_Bytes, Clock)` removes the oldest records (stored write
//!   timestamp, key as tie-break) until the total record bytes fit the budget
//!   and returns the number removed; `Max_Bytes == 0` removes nothing.
//! - `Clear()` removes every record and returns the number removed.
//! - `Count()` returns the number of stored records.
//! - Parallel workers share `&Session`; redb serializes write transactions
//!   (blocking until the prior write commits) and allows concurrent read
//!   transactions with the writer.
//!
//! ## Limits
//!
//! - `Session` is the single writer handle; do not open a second writer for
//!   the same database while it is alive (the shared `Open` owner refuses
//!   it).
//! - Write timestamps come from `Hosted::Time::System_Clock` at write time;
//!   the injected `Clock` of `Prune` is accepted for the shared GC contract,
//!   while eviction order uses the stored write timestamps.

/// The held write handle of one fact-scan cache database.
pub struct Struct {
	Inner:Tabular::Storage::Open::Access::Write_Db::Struct,
}

/// Open (creating when absent) the cache database and hold its writer handle.
pub fn Open(
	Configuration:&Hosted::FactScan::Configuration::Struct,
) -> Result<Struct, String> {
	if Configuration.Directory.as_os_str().is_empty() {
		return Err(String::from(
			"fact cache directory is empty; cannot open the cache database",
		));
	}

	std::fs::create_dir_all(&Configuration.Directory).map_err(|Why| {
		format!(
			"fact cache directory {}: {Why}",
			Configuration.Directory.display()
		)
	})?;

	let Path = super::Path::Fn(Configuration);

	let Inner = Tabular::Storage::Open::Access::Write::Fn(&Path)?;

	Ok(Struct { Inner })
}

impl Struct {
	/// Read and decode one record, or miss on any failure.
	pub fn Read<Payload:serde::de::DeserializeOwned>(
		&self,

		Key:&str,
	) -> Option<Hosted::FactScan::Record::Struct<Payload>> {
		let Bytes = self.Read_Raw(Key)?;

		super::Record::Decode::<Payload>(&Bytes, Key)
	}

	/// The stored record bytes for one key, without decoding.
	pub fn Read_Raw(&self, Key:&str) -> Option<Vec<u8>> {
		let Read = self.Inner.begin_read().ok()?;

		let Table = match Read
			.open_table(Tabular::Storage::Table::Cache::FactScan::Const)
		{
			Ok(Table) => Table,

			Err(redb::TableError::TableDoesNotExist(_)) => return None,

			Err(_) => return None,
		};

		let Value = Table.get(Key).ok()??;

		super::Record::Record_Bytes(Value.value()).map(|Bytes| Bytes.to_vec())
	}

	/// Write one typed record atomically; `Ok(false)` when already stored.
	pub fn Write<Payload:serde::Serialize>(
		&self,

		Record:&Hosted::FactScan::Record::Struct<Payload>,
	) -> Result<bool, String> {
		let Bytes = super::Record::Encode(Record)?;

		self.Write_Raw(&Record.Key, &Bytes)
	}

	/// Write raw record bytes under one content-addressed key.
	pub fn Write_Raw(&self, Key:&str, Bytes:&[u8]) -> Result<bool, String> {
		if Key.is_empty() {
			return Err(String::from("cache record needs a key"));
		}

		let mut Write = self
			.Inner
			.begin_write()
			.map_err(|Why| format!("cache begin write: {Why}"))?;

		let Changed = {
			let mut Table =
				Write
					.open_table(Tabular::Storage::Table::Cache::FactScan::Const)
					.map_err(|Why| format!("cache open table: {Why}"))?;

			let Existing = Table
				.get(Key)
				.map_err(|Why| format!("cache read {Key}: {Why}"))?
				.map(|Value| Value.value().to_vec());

			let Same = Existing
				.as_deref()
				.and_then(super::Record::Record_Bytes)
				.is_some_and(|Stored| Stored == Bytes);

			if Same {
				false
			} else {
				let Written =
					Hosted::Time::System_Clock::New().Wall_Millis();

				let Value = super::Record::Wrap(Bytes, Written);

				Table
					.insert(Key, Value.as_slice())
					.map_err(|Why| format!("cache write {Key}: {Why}"))?;

				true
			}
		};

		if Changed {
			Write
				.commit()
				.map_err(|Why| format!("cache commit {Key}: {Why}"))?;
		}

		Ok(Changed)
	}

	/// Remove the oldest records over the byte budget.
	pub fn Prune(
		&self,

		Max_Bytes:u64,

		Clock:&dyn Hosted::Time::Clock,
	) -> Result<usize, String> {
		let _Now = Clock.Wall_Millis();

		if Max_Bytes == 0 {
			return Ok(0);
		}

		let mut Write = self
			.Inner
			.begin_write()
			.map_err(|Why| format!("cache begin prune: {Why}"))?;

		let Removed = {
			let mut Table =
				Write
					.open_table(Tabular::Storage::Table::Cache::FactScan::Const)
					.map_err(|Why| format!("cache open table: {Why}"))?;

			let mut Entries:Vec<(String, u64, u64)> = Vec::new();

			let mut Total:u64 = 0;

			for Each in Table
				.iter()
				.map_err(|Why| format!("cache iterate: {Why}"))?
			{
				let (Key, Value) = Each
					.map_err(|Why| format!("cache iterate row: {Why}"))?;

				let Key = Key.value().to_string();

				let Value = Value.value();

				let (Written, Bytes) = super::Record::Unwrap(Value)
					.unwrap_or((0, Value));

				let Length = Bytes.len() as u64;

				Total = Total.saturating_add(Length);

				Entries.push((Key, Written, Length));
			}

			if Total <= Max_Bytes {
				drop(Table);

				return Ok(0);
			}

			Entries.sort_by(|Left, Right| {
				Left.1.cmp(&Right.1).then_with(|| Left.0.cmp(&Right.0))
			});

			let mut Removed = 0usize;

			for (Key, _, Length) in Entries {
				if Total <= Max_Bytes {
					break;
				}

				Table
					.remove(Key.as_str())
					.map_err(|Why| format!("cache remove {Key}: {Why}"))?;

				Total = Total.saturating_sub(Length);

				Removed += 1;
			}

			Removed
		};

		if Removed > 0 {
			Write
				.commit()
				.map_err(|Why| format!("cache commit prune: {Why}"))?;
		}

		Ok(Removed)
	}

	/// Remove every record and return how many were removed.
	pub fn Clear(&self) -> Result<usize, String> {
		let mut Write = self
			.Inner
			.begin_write()
			.map_err(|Why| format!("cache begin clear: {Why}"))?;

		let Removed = {
			let mut Table =
				Write
					.open_table(Tabular::Storage::Table::Cache::FactScan::Const)
					.map_err(|Why| format!("cache open table: {Why}"))?;

			let Count = Table
				.len()
				.map_err(|Why| format!("cache count: {Why}"))? as usize;

			if Count > 0 {
				Table
					.retain(|_, _| false)
					.map_err(|Why| format!("cache clear: {Why}"))?;
			}

			Count
		};

		if Removed > 0 {
			Write
				.commit()
				.map_err(|Why| format!("cache commit clear: {Why}"))?;
		}

		Ok(Removed)
	}

	/// The number of stored records.
	pub fn Count(&self) -> Result<usize, String> {
		let Read = self
			.Inner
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

	/// Every stored content-addressed record key.
	pub fn Keys(&self) -> Result<Vec<String>, String> {
		let Read = self
			.Inner
			.begin_read()
			.map_err(|Why| format!("cache begin read: {Why}"))?;

		let Table = match Read
			.open_table(Tabular::Storage::Table::Cache::FactScan::Const)
		{
			Ok(Table) => Table,

			Err(redb::TableError::TableDoesNotExist(_)) => return Ok(Vec::new()),

			Err(Why) => return Err(format!("cache open table: {Why}")),
		};

		let mut Keys:Vec<String> = Vec::new();

		for Each in Table
			.iter()
			.map_err(|Why| format!("cache iterate: {Why}"))?
		{
			let (Key, _) =
				Each.map_err(|Why| format!("cache iterate row: {Why}"))?;

			Keys.push(Key.value().to_string());
		}

		Ok(Keys)
	}
}

use redb::{ReadableDatabase, ReadableTable, ReadableTableMetadata};

use Hosted::Time::Clock;
