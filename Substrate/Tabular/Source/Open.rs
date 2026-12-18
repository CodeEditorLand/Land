//! # Store::Open: one writer, many read-only readers (redb SingleWriter)
//!
//! ## What this is
//!
//! The two ways a Store handle is opened: `Write` (creates if absent,
//! `SingleWriter` mode: one writer; read-only handles may share the file and
//! follow commits) and `Read` (`open_read_only` in the same mode: never takes
//! the write lock, never creates the file).
//!
//! ## Why it exists
//!
//! redb's default `ExclusiveWriter` locks the whole file: a live writer and a
//! build script (or the Console) opening the same store collide with "Database
//! already open. Cannot acquire lock". `SingleWriter` lets the writer keep the
//! file while readers follow its commits, so rails live in redb and `build.rs`
//! reads them read-only.
//!
//! ## What it refuses
//!
//! - Reading an absent store: an error, never a silent create.
//! - Mixing concurrency modes: every process must open in `SingleWriter`.

use std::path::Path;

use redb::{Builder, ConcurrencyMode, Database, ReadOnlyDatabase};

/// Open the store for writing (create when absent) in `SingleWriter` mode.
pub fn Write(Store:&Path) -> Result<Database, String> {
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

fn Write_Inner(Store:&Path) -> Result<Database, String> {
	let mut Builder_ = Builder::new();

	Builder_.set_concurrency_mode(ConcurrencyMode::SingleWriter);

	if Store.is_file() {
		S!(Context(Builder_.open(Store), Store.display()))
	} else {
		S!(Context(Builder_.create(Store), Store.display()))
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
