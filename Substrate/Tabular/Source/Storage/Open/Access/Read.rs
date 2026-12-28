//! # Tabular::Storage::Open::Access::Read: Read

/// Open the store read-only in `SingleWriter` mode (never creates the file).
pub fn Fn(Store:&Path) -> Result<ReadOnlyDatabase, String> {

	#[cfg(feature = "Console")]
	let Started = Console::Telemetry::Emit::Timestamp::Fn();

	let Outcome = Read_Inner(Store);

	#[cfg(feature = "Console")]
	{
		let Path_Attr = Store.display().to_string();

		let Error = Outcome.as_ref().err().map(|Each| Each.as_str());

		Console::Telemetry::Emit::Traces::Span::Fn(
			"store.open.read",

			"store",

			Started,

			Console::Telemetry::Emit::Timestamp::Fn(),

			&[("store.path", Path_Attr.as_str())],

			Error,
		);
	}

	Outcome
}

use std::{
	collections::HashSet,
	ops::Deref,
	path::{Path, PathBuf},
	sync::{Mutex, OnceLock},
};

use redb::{Builder, ConcurrencyMode, Database, ReadOnlyDatabase};

use crate::Storage::Open::Access::Read_Inner::Fn as Read_Inner;
