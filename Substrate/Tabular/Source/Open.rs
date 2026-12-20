//! # Tabular::Open: one writer, many read-only readers (redb SingleWriter)
//!
//! ## Contract
//!
//! - `Write` MUST create if absent in `SingleWriter` mode; `Read` MUST open
//!   read-only in the same mode, never take the write lock, never create the
//!   file.
//! - Reading an absent store MUST error, never silently create; every process
//!   MUST open in `SingleWriter`.
//!
//! ## Limits
//!
//! - A live writer and readers may share the file; readers follow commits.
//! - No mixed concurrency modes.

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
