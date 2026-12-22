//! # Tabular::Open: one writer, many read-only readers (redb SingleWriter)
//!
//! ## Contract
//!
//! - `Write` MUST create if absent in `SingleWriter` mode; `Read` MUST open
//!   read-only in the same mode, never take the write lock, never create the
//!   file.
//! - Reading an absent store MUST error, never silently create; every process
//!   MUST open in `SingleWriter`.
//! - `Locked(Cause) -> bool`: whether an error is the redb single-writer lock
//!   refusal.
//! - `Retry(Op)`: retries a store operation that fails only on `Locked`, with
//!   bounded exponential backoff (12 attempts).
//!
//! ## Limits
//!
//! - A live writer and readers may share the file; readers follow commits.
//! - No mixed concurrency modes.

use std::{
	collections::HashSet,
	ops::Deref,
	path::{Path, PathBuf},
	sync::{Mutex, OnceLock},
};

use redb::{Builder, ConcurrencyMode, Database, ReadOnlyDatabase};

/// The writer handle `Write` returns.
///
/// Dereferences to the redb `Database`; the only thing it adds is removing the
/// store from the in-process open set when dropped.
pub struct Write_Db {

	Inner:Database,

	Key:PathBuf,
}

impl Deref for Write_Db {

	type Target = Database;

	fn deref(&self) -> &Database { &self.Inner }
}

impl Drop for Write_Db {

	fn drop(&mut self) {
		if let Ok(mut Set) = Open_Set().lock() {
			Set.remove(&self.Key);
		}
	}
}

/// The stores this process currently has open for writing.
///
/// redb refuses a second open of the same store even inside the process that
/// already holds it, and reports the same error a cross-process lock refusal
/// produces. Tracking the open paths here lets `Write_Inner` tell the two
/// apart and fail fast instead of sleeping through the cross-process backoff
/// on a lock the process itself holds.
fn Open_Set() -> &'static Mutex<HashSet<PathBuf>> {

	static Open:OnceLock<Mutex<HashSet<PathBuf>>> = OnceLock::new();

	Open.get_or_init(|| Mutex::new(HashSet::new()))
}

/// One canonical key per store path: the parent directory is resolved so a
/// relative path (`../../Target/Knowledge.redb`) and an absolute one name the
/// same store.
fn Canonical(Store:&Path) -> PathBuf {

	match (
		Store.parent().and_then(|Each| std::fs::canonicalize(Each).ok()),

		Store.file_name(),
	) {
		(Some(Dir), Some(Name)) => Dir.join(Name),

		_ => Store.to_path_buf(),
	}
}

/// Open the store for writing (create when absent) in `SingleWriter` mode.
pub fn Write(Store:&Path) -> Result<Write_Db, String> {

	#[cfg(feature = "Console")]
	let Started = Console::Telemetry::Timestamp();

	let Outcome = Write_Inner(Store);

	#[cfg(feature = "Console")]
	{
		let Path_Attr = Store.display().to_string();

		let Error = Outcome.as_ref().err().map(|Each| Each.as_str());

		Console::Telemetry::Span(
			"store.open.write",

			"store",

			Started,

			Console::Telemetry::Timestamp(),

			&[("store.path", Path_Attr.as_str())],

			Error,
		);
	}

	Outcome
}

/// Whether an open error is the redb single-writer lock refusal.
pub fn Locked(Cause:&str) -> bool {

	Cause.contains("Database already open")

		|| Cause.contains("Cannot acquire lock")

		|| Cause.to_lowercase().contains("lock")
}

/// How many times opening the writer waits for another process's lock.
///
/// A running `Maintain Build`, `Rest Server` or `Rest Facts` holds the
/// single-writer lock for the length of its store write; a nested step that
/// needs the same store retries with bounded exponential backoff instead of
/// aborting on the first refusal.
const Lock_Attempts:usize = 12;

fn Write_Inner(Store:&Path) -> Result<Write_Db, String> {

	let Key = Canonical(Store);

	if Open_Set().lock().map(|Set| Set.contains(&Key)).unwrap_or(false) {
		return Err(format!(
			"{}: store already open in this process; reuse the held writer \
			 handle instead of reopening",
			Store.display()
		));
	}

	let mut Delay = 250u64;

	let mut Attempt = 0usize;

	loop {
		let mut Builder_ = Builder::new();

		Builder_.set_concurrency_mode(ConcurrencyMode::SingleWriter);

		match if Store.is_file() {
			S!(Context(Builder_.open(Store), Store.display()))
		} else {
			S!(Context(Builder_.create(Store), Store.display()))
		} {
			Ok(Inner) => {
				if let Ok(mut Set) = Open_Set().lock() {
					Set.insert(Key.clone());
				}

				return Ok(Write_Db { Inner, Key });
			},

			Err(Cause) if Locked(&Cause) && Attempt < Lock_Attempts => {
				std::thread::sleep(std::time::Duration::from_millis(Delay));

				Delay = (Delay * 2).min(4000);

				Attempt += 1;
			},

			Err(Cause) => return Err(Cause),
		}
	}
}

/// Retry a store operation that fails only because another process holds the
/// store lock, with bounded exponential backoff (12 attempts, ≈30 s total).
pub fn Retry<T>(Op:impl Fn() -> Result<T, String>) -> Result<T, String> {

	let mut Delay = 100u64;

	let mut Attempt = 0usize;

	loop {
		match Op() {
			Ok(Value) => return Ok(Value),

			Err(Cause) if Locked(&Cause) && Attempt < Lock_Attempts => {
				std::thread::sleep(std::time::Duration::from_millis(Delay));

				Delay = (Delay * 2).min(4000);

				Attempt += 1;
			},

			Err(Cause) => return Err(Cause),
		}
	}
}

/// Open the store read-only in `SingleWriter` mode (never creates the file).
pub fn Read(Store:&Path) -> Result<ReadOnlyDatabase, String> {

	#[cfg(feature = "Console")]
	let Started = Console::Telemetry::Timestamp();

	let Outcome = Read_Inner(Store);

	#[cfg(feature = "Console")]
	{
		let Path_Attr = Store.display().to_string();

		let Error = Outcome.as_ref().err().map(|Each| Each.as_str());

		Console::Telemetry::Span(
			"store.open.read",

			"store",

			Started,

			Console::Telemetry::Timestamp(),

			&[("store.path", Path_Attr.as_str())],

			Error,
		);
	}

	Outcome
}

fn Read_Inner(Store:&Path) -> Result<ReadOnlyDatabase, String> {

	S!(Guard(
		Store.is_file(),

		format!(
			"store absent: `{}` - nothing has published yet",

			Store.display()
		)
	));

	let mut Builder_ = Builder::new();

	Builder_.set_concurrency_mode(ConcurrencyMode::SingleWriter);

	S!(Context(Builder_.open_read_only(Store), Store.display()))
}
