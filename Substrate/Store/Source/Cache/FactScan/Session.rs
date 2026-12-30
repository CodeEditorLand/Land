//! # LibraryStore::Cache::FactScan::Session: the single held writer of one scan
//!
//! ## Contract
//!
//! - `Struct` holds the one `Tabular::Storage::Open::Access::Write::Fn` handle
//!   of the cache database for the lifetime of one scan; `Open` creates the
//!   configured cache directory and database when absent and refuses an empty
//!   directory. `Open` is strict: when another writer holds the database the
//!   shared bounded single-writer wait applies and a refusal is an error.
//! - `Open_Advisory` is the scan-facing open: it tries the strict writer `Open`
//!   first, and when that fails while the cache database file exists it opens
//!   the database read-only (`Tabular::Storage::Open::Access::Read`) as an
//!   advisory read-only session. A read-only session shares the file with the
//!   writer and follows its commits: `Read`, `Read_Raw`, `Count` and `Keys`
//!   work, `Write`/`Write_Raw` are advisory no-ops returning `Ok(false)`,
//!   `Flush`/`Prune` return `Ok(0)` and `Clear` is an error. A failed writer
//!   open with no usable database is an error; the caller keeps the uncached
//!   scan path.
//! - `Write(Record)` validates the envelope's schema and key, encodes it once
//!   and buffers it in the session's bounded pending batch. It returns
//!   `Ok(false)` when the exact record bytes are already buffered or stored
//!   (leaving the stored write timestamp untouched) and `Ok(true)` when the
//!   record is new or heals a differing or corrupt record. Buffered records are
//!   committed together in one redb write transaction when the configured batch
//!   bound (`Configuration::Batch_Records` records or
//!   `Configuration::Batch_Bytes` record bytes) is reached, on `Flush`, on
//!   `Prune`/`Clear`/`Count`/`Keys`, and best-effort when the session drops. A
//!   failed commit discards the buffered batch and returns the error to the
//!   write that triggered it (the cache is advisory).
//! - `Read_Raw(Key)` returns the stored record bytes without decoding, and
//!   `Write_Raw(Key, Bytes)` stores raw record bytes through the same buffered
//!   path (healing and repair controls). Both are the low-level primitives the
//!   typed `Read`/`Write` build on. `Read`/`Read_Raw` see the session's own
//!   buffered records before the database.
//! - `Flush()` commits the buffered records in one redb write transaction and
//!   returns how many records were committed; an empty batch commits nothing.
//! - `Prune(Max_Bytes, Clock)` commits the buffered records; when `Max_Bytes >
//!   0` it first removes every record whose envelope `Version` differs from the
//!   configuration `Version` the session was opened with (stale collector
//!   generations), then removes the oldest remaining records (stored write
//!   timestamp, key as tie-break) until the total record bytes fit the budget,
//!   and returns the number removed. `Max_Bytes == 0` disables the prune and
//!   removes nothing.
//! - `Clear()` commits the buffered records, removes every record and returns
//!   the number removed.
//! - `Count()` commits the buffered records and returns the number of stored
//!   records; `Keys()` commits them and returns every stored key.
//! - Parallel workers share `&Session`; the pending batch is synchronized, one
//!   worker commits a batch while the others wait, and redb allows concurrent
//!   read transactions with the writer.
//!
//! ## Limits
//!
//! - `Session` is the single writer handle; do not open a second writer for the
//!   same database while it is alive (the shared `Open` owner refuses it).
//!   `Open_Advisory` never opens a second writer: it falls back to read-only.
//! - Write timestamps come from `Hosted::Time::System_Clock` when a batch is
//!   committed (one stamp per committed batch); the injected `Clock` of `Prune`
//!   is accepted for the shared GC contract, while eviction order uses the
//!   stored write timestamps. Stale-generation eviction compares the envelope
//!   `Version` with the configuration `Version` the session was opened with;
//!   records whose header is not a well-formed envelope for the key (corrupt,
//!   foreign or raw bytes) carry no version and are evicted only by the byte
//!   budget.
//! - A failed commit loses the uncommitted batch; a lost record only costs one
//!   recomputation.
//! - A session never compacts the file: callers that removed records drop the
//!   session and call `Compact::Fn` to return freed pages to the filesystem.

/// The held handle of one fact-scan cache database.
pub struct Struct {

	Inner:Inner,

	Pending:Mutex<Pending>,

	Batch_Records:usize,

	Batch_Bytes:usize,

	Version:String,
}

enum Inner {

	Write(Tabular::Storage::Open::Access::Write_Db::Struct),

	Read(redb::ReadOnlyDatabase),
}

struct Pending {

	Records:BTreeMap<String, Vec<u8>>,

	Bytes:usize,
}

impl Pending {

	fn New() -> Self { Pending { Records:BTreeMap::new(), Bytes:0 } }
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

	Ok(Struct::From_Write(Inner, Configuration))
}

/// Open the cache database for a scan: the strict writer when available, else
/// a read-only advisory session over the existing database.
pub fn Open_Advisory(
	Configuration:&Hosted::FactScan::Configuration::Struct,
) -> Result<Struct, String> {

	match Open(Configuration) {
		Ok(Session) => Ok(Session),

		Err(Why) => {
			if Configuration.Directory.as_os_str().is_empty() {
				return Err(Why);
			}

			let Path = super::Path::Fn(Configuration);

			if !Path.is_file() {
				return Err(Why);
			}

			let Inner = Tabular::Storage::Open::Access::Read::Fn(&Path)
				.map_err(|Read_Why| {
					format!("{Why}; read-only cache open: {Read_Why}")
				})?;

			Ok(Struct {
				Inner:Inner::Read(Inner),

				Pending:Mutex::new(Pending::New()),

				Batch_Records:Configuration.Batch_Records,

				Batch_Bytes:Configuration.Batch_Bytes,

				Version:Configuration.Version.clone(),
			})
		},
	}
}

impl Struct {

	fn From_Write(
		Inner:Tabular::Storage::Open::Access::Write_Db::Struct,

		Configuration:&Hosted::FactScan::Configuration::Struct,
	) -> Self {
		Struct {
			Inner:Inner::Write(Inner),

			Pending:Mutex::new(Pending::New()),

			Batch_Records:Configuration.Batch_Records,

			Batch_Bytes:Configuration.Batch_Bytes,

			Version:Configuration.Version.clone(),
		}
	}

	/// Whether this session holds the writer handle (false for an advisory
	/// read-only session).
	pub fn Is_Writable(&self) -> bool { matches!(&self.Inner, Inner::Write(_)) }

	fn Begin_Read(&self) -> Result<redb::ReadTransaction, String> {
		match &self.Inner {
			Inner::Write(Database) => {
				Database
					.begin_read()
					.map_err(|Why| format!("cache begin read: {Why}"))
			},

			Inner::Read(Database) => {
				Database
					.begin_read()
					.map_err(|Why| format!("cache begin read: {Why}"))
			},
		}
	}

	fn Begin_Write(&self) -> Result<redb::WriteTransaction, String> {
		match &self.Inner {
			Inner::Write(Database) => {
				Database
					.begin_write()
					.map_err(|Why| format!("cache begin write: {Why}"))
			},

			Inner::Read(_) => Err(String::from("cache session is read-only")),
		}
	}

	fn Pending_Lock(&self) -> MutexGuard<'_, Pending> {
		self.Pending.lock().unwrap_or_else(|Each| Each.into_inner())
	}

	/// Read and decode one record, or miss on any failure.
	pub fn Read(&self, Key:&str) -> Option<super::Record::Envelope> {
		let Bytes = self.Read_Raw(Key)?;

		super::Record::Decode(&Bytes, Key)
	}

	/// The stored record bytes for one key, without decoding.
	pub fn Read_Raw(&self, Key:&str) -> Option<Vec<u8>> {
		let Buffered = {
			let Pending = self.Pending_Lock();

			Pending.Records.get(Key).cloned()
		};

		if let Some(Bytes) = Buffered {
			return Some(Bytes);
		}

		self.Stored_Raw(Key)
	}

	fn Stored_Raw(&self, Key:&str) -> Option<Vec<u8>> {
		let Read = self.Begin_Read().ok()?;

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

	/// Write one typed record; `Ok(false)` when already buffered or stored.
	pub fn Write(
		&self,

		Record:&super::Record::Envelope,
	) -> Result<bool, String> {
		let Bytes = super::Record::Encode(Record)?;

		self.Write_Raw(&Record.Key, &Bytes)
	}

	/// Write raw record bytes under one content-addressed key.
	pub fn Write_Raw(&self, Key:&str, Bytes:&[u8]) -> Result<bool, String> {
		if Key.is_empty() {
			return Err(String::from("cache record needs a key"));
		}

		if !self.Is_Writable() {
			return Ok(false);
		}

		let mut Pending = self.Pending_Lock();

		if let Some(Existing) = Pending.Records.get(Key).cloned() {
			if Existing.as_slice() == Bytes {
				return Ok(false);
			}

			Pending.Bytes = Pending.Bytes.saturating_sub(Existing.len());

			Pending.Bytes = Pending.Bytes.saturating_add(Bytes.len());

			Pending.Records.insert(Key.to_string(), Bytes.to_vec());

			if self.Batch_Full(&Pending) {
				self.Flush_Pending(&mut Pending)?;
			}

			return Ok(true);
		}

		if let Some(Stored) = self.Stored_Raw(Key) {
			if super::Record::Record_Bytes(&Stored)
				.is_some_and(|Stored| Stored == Bytes)

			{
				return Ok(false);
			}
		}

		Pending.Records.insert(Key.to_string(), Bytes.to_vec());

		Pending.Bytes = Pending.Bytes.saturating_add(Bytes.len());

		if self.Batch_Full(&Pending) {
			self.Flush_Pending(&mut Pending)?;
		}

		Ok(true)
	}

	fn Batch_Full(&self, Pending:&Pending) -> bool {
		(self.Batch_Records > 0 && Pending.Records.len() >= self.Batch_Records)

			|| (self.Batch_Bytes > 0 && Pending.Bytes >= self.Batch_Bytes)
	}

	fn Flush_Pending(&self, Pending:&mut Pending) -> Result<usize, String> {
		if Pending.Records.is_empty() {
			return Ok(0);
		}

		let Records = std::mem::take(&mut Pending.Records);

		Pending.Bytes = 0;

		let mut Write = self.Begin_Write()?;

		let Written = Hosted::Time::System_Clock::New().Wall_Millis();

		let mut Table = Write
			.open_table(Tabular::Storage::Table::Cache::FactScan::Const)
			.map_err(|Why| format!("cache open table: {Why}"))?;

		let mut Count = 0usize;

		for (Key, Bytes) in &Records {
			let Value = super::Record::Wrap(Bytes, Written);

			Table
				.insert(Key.as_str(), Value.as_slice())
				.map_err(|Why| format!("cache write {Key}: {Why}"))?;

			Count += 1;
		}

		drop(Table);

		Write.commit().map_err(|Why| format!("cache commit: {Why}"))?;

		Ok(Count)
	}

	/// Commit the buffered records in one redb write transaction.
	pub fn Flush(&self) -> Result<usize, String> {
		if !self.Is_Writable() {
			return Ok(0);
		}

		let mut Pending = self.Pending_Lock();

		self.Flush_Pending(&mut Pending)
	}

	/// Remove the oldest records over the byte budget.
	pub fn Prune(
		&self,

		Max_Bytes:u64,

		Clock:&dyn Hosted::Time::Clock,
	) -> Result<usize, String> {
		let _Now = Clock.Wall_Millis();

		if !self.Is_Writable() {
			return Ok(0);
		}

		self.Flush()?;

		if Max_Bytes == 0 {
			return Ok(0);
		}

		let mut Write = self.Begin_Write()?;

		let Removed = {
			let mut Table = Write
				.open_table(Tabular::Storage::Table::Cache::FactScan::Const)
				.map_err(|Why| format!("cache open table: {Why}"))?;

			let mut Entries:Vec<(String, u64, u64, bool)> = Vec::new();

			let mut Total:u64 = 0;

			for Each in
				Table.iter().map_err(|Why| format!("cache iterate: {Why}"))?
			{
				let (Key, Value) =
					Each.map_err(|Why| format!("cache iterate row: {Why}"))?;

				let Key = Key.value().to_string();

				let Value = Value.value();

				let (Written, Bytes) =
					super::Record::Unwrap(Value).unwrap_or((0, Value));

				let Length = Bytes.len() as u64;

				let Stale = super::Record::Record_Version(Bytes, &Key)
					.is_some_and(|Version| Version != self.Version.as_str());

				Total = Total.saturating_add(Length);

				Entries.push((Key, Written, Length, Stale));
			}

			let mut Remaining:Vec<(String, u64, u64)> = Vec::new();

			let mut Removed = 0usize;

			for (Key, Written, Length, Stale) in Entries {
				if Stale {
					Table
						.remove(Key.as_str())
						.map_err(|Why| format!("cache remove {Key}: {Why}"))?;

					Total = Total.saturating_sub(Length);

					Removed += 1;
				} else {
					Remaining.push((Key, Written, Length));
				}
			}

			if Total > Max_Bytes {
				Remaining.sort_by(|Left, Right| {
					Left.1.cmp(&Right.1).then_with(|| Left.0.cmp(&Right.0))
				});

				for (Key, _, Length) in Remaining {
					if Total <= Max_Bytes {
						break;
					}

					Table
						.remove(Key.as_str())
						.map_err(|Why| format!("cache remove {Key}: {Why}"))?;

					Total = Total.saturating_sub(Length);

					Removed += 1;
				}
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
		if !self.Is_Writable() {
			return Err(String::from("cache session is read-only"));
		}

		self.Flush()?;

		let mut Write = self.Begin_Write()?;

		let Removed = {
			let mut Table = Write
				.open_table(Tabular::Storage::Table::Cache::FactScan::Const)
				.map_err(|Why| format!("cache open table: {Why}"))?;

			let Count =
				Table.len().map_err(|Why| format!("cache count: {Why}"))?
					as usize;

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
		self.Flush()?;

		let Read = self.Begin_Read()?;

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
		self.Flush()?;

		let Read = self.Begin_Read()?;

		let Table = match Read
			.open_table(Tabular::Storage::Table::Cache::FactScan::Const)

		{
			Ok(Table) => Table,

			Err(redb::TableError::TableDoesNotExist(_)) => {
				return Ok(Vec::new());
			},

			Err(Why) => return Err(format!("cache open table: {Why}")),
		};

		let mut Keys:Vec<String> = Vec::new();

		for Each in
			Table.iter().map_err(|Why| format!("cache iterate: {Why}"))?
		{
			let (Key, _) =
				Each.map_err(|Why| format!("cache iterate row: {Why}"))?;

			Keys.push(Key.value().to_string());
		}

		Ok(Keys)
	}
}

impl Drop for Struct {

	fn drop(&mut self) { let _ = self.Flush(); }
}

use std::{
	collections::BTreeMap,
	sync::{Mutex, MutexGuard},
};

use redb::{ReadableDatabase, ReadableTable, ReadableTableMetadata};

use Hosted::Time::Clock;
