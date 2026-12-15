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
//! build script (or the REPL) opening the same store collide with "Database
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
	#[cfg(feature = "REPL")]
	let Started = REPL::Telemetry::Timestamp();

	let Outcome = Write_Inner(Store);

	#[cfg(feature = "REPL")]
	{
		let Path_Attr = Store.display().to_string();

		let Error = Outcome.as_ref().err().map(|Each| Each.as_str());

		REPL::Telemetry::Span(
			"store.open.write",
			"store",
			Started,
			REPL::Telemetry::Timestamp(),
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
		Builder_
			.open(Store)
			.map_err(|Each| format!("{}: {Each}", Store.display()))
	} else {
		Builder_
			.create(Store)
			.map_err(|Each| format!("{}: {Each}", Store.display()))
	}
}

/// Open the store read-only in `SingleWriter` mode (never creates the file).
pub fn Read(Store:&Path) -> Result<ReadOnlyDatabase, String> {
	#[cfg(feature = "REPL")]
	let Started = REPL::Telemetry::Timestamp();

	let Outcome = Read_Inner(Store);

	#[cfg(feature = "REPL")]
	{
		let Path_Attr = Store.display().to_string();

		let Error = Outcome.as_ref().err().map(|Each| Each.as_str());

		REPL::Telemetry::Span(
			"store.open.read",
			"store",
			Started,
			REPL::Telemetry::Timestamp(),
			&[("store.path", Path_Attr.as_str())],
			Error,
		);
	}

	Outcome
}

fn Read_Inner(Store:&Path) -> Result<ReadOnlyDatabase, String> {
	if !Store.is_file() {
		return Err(format!(
			"store absent: `{}` - nothing has published yet",
			Store.display()
		));
	}

	let mut Builder_ = Builder::new();

	Builder_.set_concurrency_mode(ConcurrencyMode::SingleWriter);

	Builder_
		.open_read_only(Store)
		.map_err(|Each| format!("{}: {Each}", Store.display()))
}
