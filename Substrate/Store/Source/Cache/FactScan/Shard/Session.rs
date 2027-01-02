//! # LibraryStore::Cache::FactScan::Shard::Session: one held session per source-group shard
//!
//! ## Contract
//!
//! - `Open(<Configuration>) -> Result<Struct, String>` adopts a legacy
//!   `<Directory>/records.redb` through `Migrate::Fn`, then opens one strict
//!   single-writer `Session::ShardSessionRow` for every source-group shard
//!   under `<Directory>/<shard>/records.redb`; an empty cache directory or any
//!   shard open failure is an error.
//! - `Open_Advisory(<Configuration>) -> Result<Struct, String>` is the
//!   scan-facing open: it adopts the legacy database through `Migrate::Fn` and
//!   opens each shard through the existing `Session::Open_Advisory`, so a shard
//!   whose writer is held falls back read-only while the other shards stay
//!   writable; a failed shard open is skipped (its reads miss and writes return
//!   an error) and recorded as `Shard::Metrics::Isolated`, and only when no
//!   shard can be opened is it an error.
//! - `Read(Relative, Key)` / `Read_Raw(Relative, Key)` route to
//!   `Of::Relative(Relative)`; `Write(Record)` routes by `Record.Relative`;
//!   `Write_Raw(Relative, Key, Bytes)` and `Remove(Relative, Key)` route by
//!   `Relative`; each shard keeps the existing bounded batch, healing, advisory
//!   read-only and flush semantics.
//! - `Is_Writable()` is true when at least one shard session holds a writer.
//! - `Flush()` commits every shard and sums the written/removed count.
//! - `Prune_Each(Max_Bytes, Clock)` commits every shard, measures each shard's
//!   record bytes through `Session::Record_Bytes`, allocates each shard a
//!   proportional share of `Max_Bytes` (at least one byte when `Max_Bytes > 0`
//!   so stale-generation eviction still runs) and prunes that shard with its
//!   share; the sum of retained record bytes stays at most `Max_Bytes` and the
//!   per-shard removal counts are returned. `Prune` returns the total removed;
//!   `Max_Bytes == 0` disables pruning in every shard.
//! - `Clear_Each`/`Clear` remove every record of every shard when all shard
//!   sessions are writable (a read-only shard refuses the whole clear); `Count`
//!   sums shard counts; `Keys` merges every shard's keys in sorted order.
//! - `Record_Bytes_Each`/`Record_Bytes` measure each shard's stored record
//!   bytes (and the total) through `Session::Record_Bytes`.
//! - `Collect_Garbage(Keep, Limit)` runs the existing single-database GC on
//!   every present shard with the same global live-key superset;
//!   `Collect_Garbage_By_Shard(Keep, Limit)` uses each shard's own live-key
//!   set; `Collect_Garbage_Each`/`Collect_Garbage_By_Shard_Each` return the
//!   removed count per shard; `Collect_Garbage_Shard(Shard, Keep, Limit)`
//!   targets one shard. A shard error is collected while the other shards still
//!   run, then reported; a skipped/absent shard never blocks the others.
//!
//! ## Limits
//!
//! - All eight shard databases are opened eagerly by `Open`/`Open_Advisory`; an
//!   unused shard is an empty redb database until a record routes to it.
//! - Shard routing is by `Relative` only; the same key written under a
//!   different `Relative` would live in another shard (keys embed `Relative`,
//!   so normal producers never do this).

/// Proportional per-shard prune budgets from measured record bytes; the sum of
/// budgets is at most `Max_Bytes` and every shard with `Max_Bytes > 0` gets at
/// least one byte so stale-generation eviction still runs.
pub(super) fn Budgets(
	Bytes_By_Shard: &BBTreeMap<FactScanShard, u64>,

	Max_Bytes: u64,
) -> BBTreeMap<FactScanShard, u64> {
	let Total_Bytes: u64 =
		Bytes_By_Shard.values().copied().fold(0u64, u64::saturating_add);

	let mut Budgets: BBTreeMap<FactScanShard, u64> = BBTreeMap::new();

	for Shard in super::All::Fn() {
		let Bytes = Bytes_By_Shard.get(&Shard).copied().unwrap_or(0);

		let Budget = if Max_Bytes == 0 {
			0u64
		} else if Total_Bytes == 0 {
			1u64
		} else {
			let Scaled = u128::from(Max_Bytes)
				.saturating_mul(u128::from(Bytes))
				/ u128::from(Total_Bytes);

			u64::try_from(Scaled).unwrap_or(u64::MAX).max(1)
		};

		Budgets.insert(Shard, Budget);
	}

	Budgets
}

/// One held session per upstream source-group shard.
pub struct ShardSessionRow {
	Shards: BBTreeMap<FactScanShard, Shard_Session>,
}

/// Open the sharded cache strictly for writing, adopting a legacy database
/// first.
pub fn Open(
	Configuration: &Hosted::FactScan::Configuration::FactScanConfigurationRow,
) -> Result<ShardSessionRow, String> {
	if Configuration.Directory.as_os_str().is_empty() {
		return Err(String::from(
			"fact cache directory is empty; cannot open the cache database",
		));
	}

	let _ = super::Migrate::Fn(Configuration)?;

	let mut Shards: BBTreeMap<FactScanShard, Shard_Session> = BBTreeMap::new();

	for Shard in super::All::Fn() {
		let Shard_Configuration =
			super::Configuration::Fn(Configuration, Shard);

		let Session = super::super::Session::Open(&Shard_Configuration)?;

		Shards.insert(Shard, Session);
	}

	Ok(ShardSessionRow { Shards })
}

/// Open the sharded cache for a scan: per-shard strict writer when available,
/// else that shard's read-only advisory session; adopts a legacy database
/// first.
pub fn Open_Advisory(
	Configuration: &Hosted::FactScan::Configuration::FactScanConfigurationRow,
) -> Result<ShardSessionRow, String> {
	if Configuration.Directory.as_os_str().is_empty() {
		return Err(String::from(
			"fact cache directory is empty; cannot open the cache database",
		));
	}

	let _ = super::Migrate::Fn(Configuration)?;

	let mut Shards: BBTreeMap<FactScanShard, Shard_Session> = BBTreeMap::new();

	let mut Errors: Vec<String> = Vec::new();

	for Shard in super::All::Fn() {
		let Shard_Configuration =
			super::Configuration::Fn(Configuration, Shard);

		match super::super::Session::Open_Advisory(&Shard_Configuration) {
			Ok(Session) => {
				Shards.insert(Shard, Session);
			},

			Err(Why) => {
				super::Metrics::Isolated(Shard, 1);

				Errors.push(format!("{}: {Why}", Shard.Name()));
			},
		}
	}

	if Shards.is_empty() {
		return Err(if Errors.is_empty() {
			String::from("fact cache has no shards")
		} else {
			Errors.join("; ")
		});
	}

	Ok(ShardSessionRow { Shards })
}

impl ShardSessionRow {
	fn Session(&self, Shard: FactScanShard) -> Result<&Shard_Session, String> {
		self.Shards.get(&Shard).ok_or_else(|| {
			format!("cache shard `{}` is unavailable", Shard.Name())
		})
	}

	/// Whether at least one shard session holds a writer handle.
	pub fn Is_Writable(&self) -> bool {
		self.Shards.values().any(|Each| Each.Is_Writable())
	}

	/// Read and decode one record from its `Relative` shard, or miss.
	pub fn Read(
		&self,

		Relative: &str,

		Key: &str,
	) -> Option<super::super::Record::Envelope> {
		self.Shards
			.get(&super::Of::Relative(Relative))
			.and_then(|Session| Session.Read(Key))
	}

	/// Read one record's stored bytes from its `Relative` shard, without
	/// decoding.
	pub fn Read_Raw(&self, Relative: &str, Key: &str) -> Option<Vec<u8>> {
		self.Shards
			.get(&super::Of::Relative(Relative))
			.and_then(|Session| Session.Read_Raw(Key))
	}

	/// Write one typed record into its `Record.Relative` shard.
	pub fn Write(
		&self,

		Record: &super::super::Record::Envelope,
	) -> Result<bool, String> {
		let Shard = super::Of::Relative(&Record.Relative);

		self.Session(Shard)?.Write(Record)
	}

	/// Write raw record bytes into the shard selected by `Relative`.
	pub fn Write_Raw(
		&self,

		Relative: &str,

		Key: &str,

		Bytes: &[u8],
	) -> Result<bool, String> {
		let Shard = super::Of::Relative(Relative);

		self.Session(Shard)?.Write_Raw(Key, Bytes)
	}

	/// Remove one record from the shard selected by `Relative`.
	pub fn Remove(&self, Relative: &str, Key: &str) -> Result<bool, String> {
		let Shard = super::Of::Relative(Relative);

		self.Session(Shard)?.Remove(Key)
	}

	/// Commit every shard's buffered records and sum the changed records.
	pub fn Flush(&self) -> Result<usize, String> {
		let mut Total = 0usize;

		for Session in self.Shards.values() {
			Total = Total.saturating_add(Session.Flush()?);
		}

		Ok(Total)
	}

	/// The stored record bytes of each shard database.
	pub fn Record_Bytes_Each(
		&self,
	) -> Result<BBTreeMap<FactScanShard, u64>, String> {
		let mut Bytes: BBTreeMap<FactScanShard, u64> = BBTreeMap::new();

		for Shard in super::All::Fn() {
			let Each_Bytes = match self.Shards.get(&Shard) {
				Some(Session) => Session.Record_Bytes()?,

				None => 0,
			};

			Bytes.insert(Shard, Each_Bytes);
		}

		Ok(Bytes)
	}

	/// The total stored record bytes across every shard database.
	pub fn Record_Bytes(&self) -> Result<u64, String> {
		let Bytes = self.Record_Bytes_Each()?;

		Ok(Bytes.values().copied().fold(0u64, u64::saturating_add))
	}

	/// Prune each shard with its proportional share of `Max_Bytes` and return
	/// the removed count per shard.
	pub fn Prune_Each(
		&self,

		Max_Bytes: u64,

		Clock: &dyn Hosted::Time::Clock::Clock,
	) -> Result<BBTreeMap<FactScanShard, usize>, String> {
		let mut Removed: BBTreeMap<FactScanShard, usize> = BBTreeMap::new();

		if Max_Bytes == 0 {
			for Shard in super::All::Fn() {
				if let Some(Session) = self.Shards.get(&Shard) {
					let _ = Session.Prune(0, Clock)?;
				}

				Removed.insert(Shard, 0);
			}

			return Ok(Removed);
		}

		let mut Bytes_By_Shard: BBTreeMap<FactScanShard, u64> =
			BBTreeMap::new();

		for Shard in super::All::Fn() {
			let Bytes = match self.Shards.get(&Shard) {
				Some(Session) => Session.Record_Bytes()?,

				None => 0,
			};

			Bytes_By_Shard.insert(Shard, Bytes);
		}

		let Shares = Budgets(&Bytes_By_Shard, Max_Bytes);

		for Shard in super::All::Fn() {
			let Budget = Shares.get(&Shard).copied().unwrap_or(0);

			let Count = match self.Shards.get(&Shard) {
				Some(Session) => Session.Prune(Budget, Clock)?,

				None => 0,
			};

			Removed.insert(Shard, Count);
		}

		Ok(Removed)
	}

	/// Prune every shard with its proportional share of `Max_Bytes`.
	pub fn Prune(
		&self,

		Max_Bytes: u64,

		Clock: &dyn Hosted::Time::Clock::Clock,
	) -> Result<usize, String> {
		let Removed = self.Prune_Each(Max_Bytes, Clock)?;

		Ok(Removed.values().copied().sum())
	}

	/// Clear every shard and return the removed count per shard.
	pub fn Clear_Each(
		&self,
	) -> Result<BBTreeMap<FactScanShard, usize>, String> {
		if self.Shards.values().any(|Each| !Each.Is_Writable()) {
			return Err(String::from("cache session is read-only"));
		}

		let mut Removed: BBTreeMap<FactScanShard, usize> = BBTreeMap::new();

		for Shard in super::All::Fn() {
			let Count = match self.Shards.get(&Shard) {
				Some(Session) => Session.Clear()?,

				None => 0,
			};

			Removed.insert(Shard, Count);
		}

		Ok(Removed)
	}

	/// Clear every shard and return the total removed count.
	pub fn Clear(&self) -> Result<usize, String> {
		let Removed = self.Clear_Each()?;

		Ok(Removed.values().copied().sum())
	}

	/// The number of records across every shard.
	pub fn Count(&self) -> Result<usize, String> {
		let mut Total = 0usize;

		for Session in self.Shards.values() {
			Total = Total.saturating_add(Session.Count()?);
		}

		Ok(Total)
	}

	/// Every stored key across every shard, merged in sorted order.
	pub fn Keys(&self) -> Result<Vec<String>, String> {
		let mut Keys: Vec<String> = Vec::new();

		for Session in self.Shards.values() {
			Keys.extend(Session.Keys()?);
		}

		Keys.sort_unstable();

		Keys.dedup();

		Ok(Keys)
	}

	/// Remove unreferenced records in every shard using one global live-key set
	/// and return the removed count per shard.
	pub fn Collect_Garbage_Each(
		&self,

		Keep: &BBTreeSet<String>,

		Limit: usize,
	) -> Result<BBTreeMap<FactScanShard, usize>, String> {
		let mut Removed: BBTreeMap<FactScanShard, usize> = BBTreeMap::new();

		let mut Total = 0usize;

		let mut Errors: Vec<String> = Vec::new();

		for Shard in super::All::Fn() {
			let mut Count = 0usize;

			if Limit == 0 || Total < Limit {
				if let Some(Session) = self.Shards.get(&Shard) {
					let Remaining = if Limit > 0 { Limit - Total } else { 0 };

					match Session.Collect_Garbage(Keep, Remaining) {
						Ok(Each) => {
							Count = Each;

							Total = Total.saturating_add(Each);

							super::Metrics::Garbage(Shard, Each as u64, 0);
						},

						Err(Why) => {
							super::Metrics::Garbage(Shard, 0, 1);

							super::Metrics::Isolated(Shard, 1);

							Errors.push(format!("{}: {Why}", Shard.Name()));
						},
					}
				}
			}

			Removed.insert(Shard, Count);
		}

		if Errors.is_empty() { Ok(Removed) } else { Err(Errors.join("; ")) }
	}

	/// Remove unreferenced records in every shard using one global live-key
	/// set.
	pub fn Collect_Garbage(
		&self,

		Keep: &BBTreeSet<String>,

		Limit: usize,
	) -> Result<usize, String> {
		let Removed = self.Collect_Garbage_Each(Keep, Limit)?;

		Ok(Removed.values().copied().sum())
	}

	/// Remove unreferenced records using each shard's own live-key set and
	/// return the removed count per shard.
	pub fn Collect_Garbage_By_Shard_Each(
		&self,

		Keep: &BBTreeMap<FactScanShard, BBTreeSet<String>>,

		Limit: usize,
	) -> Result<BBTreeMap<FactScanShard, usize>, String> {
		let mut Removed: BBTreeMap<FactScanShard, usize> = BBTreeMap::new();

		let mut Total = 0usize;

		let mut Errors: Vec<String> = Vec::new();

		for Shard in super::All::Fn() {
			let mut Count = 0usize;

			if Limit == 0 || Total < Limit {
				if let (Some(Session), Some(Shard_Keep)) =
					(self.Shards.get(&Shard), Keep.get(&Shard))
				{
					if !Shard_Keep.is_empty() {
						let Remaining =
							if Limit > 0 { Limit - Total } else { 0 };

						match Session.Collect_Garbage(Shard_Keep, Remaining) {
							Ok(Each) => {
								Count = Each;

								Total = Total.saturating_add(Each);

								super::Metrics::Garbage(Shard, Each as u64, 0);
							},

							Err(Why) => {
								super::Metrics::Garbage(Shard, 0, 1);

								super::Metrics::Isolated(Shard, 1);

								Errors.push(format!("{}: {Why}", Shard.Name()));
							},
						}
					}
				}
			}

			Removed.insert(Shard, Count);
		}

		if Errors.is_empty() { Ok(Removed) } else { Err(Errors.join("; ")) }
	}

	/// Remove unreferenced records using each shard's own live-key set.
	pub fn Collect_Garbage_By_Shard(
		&self,

		Keep: &BBTreeMap<FactScanShard, BBTreeSet<String>>,

		Limit: usize,
	) -> Result<usize, String> {
		let Removed = self.Collect_Garbage_By_Shard_Each(Keep, Limit)?;

		Ok(Removed.values().copied().sum())
	}

	/// Remove unreferenced records from one shard with its own live-key set.
	pub fn Collect_Garbage_Shard(
		&self,

		Shard: FactScanShard,

		Keep: &BBTreeSet<String>,

		Limit: usize,
	) -> Result<usize, String> {
		match self.Session(Shard)?.Collect_Garbage(Keep, Limit) {
			Ok(Count) => {
				super::Metrics::Garbage(Shard, Count as u64, 0);

				Ok(Count)
			},

			Err(Why) => {
				super::Metrics::Garbage(Shard, 0, 1);

				Err(Why)
			},
		}
	}
}

use bbtree::unsync::{BBTreeMap, BBTreeSet};

use super::{super::Session::FactScanSession as Shard_Session, FactScanShard};
