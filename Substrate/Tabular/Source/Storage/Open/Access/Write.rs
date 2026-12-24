//! # Tabular::Storage::Open::Access::Write: Write

use std::{
	collections::HashSet,
	ops::Deref,
	path::{Path, PathBuf},
	sync::{Mutex, OnceLock},
};
use redb::{Builder, ConcurrencyMode, Database, ReadOnlyDatabase};

use crate::Storage::Open::Access::Write_Db::Struct as Write_Db;
use crate::Storage::Open::Access::Write_Inner::Fn as Write_Inner;

/// Open the store for writing (create when absent) in `SingleWriter` mode.
pub fn Fn(Store:&Path) -> Result<Write_Db, String> {
	#[cfg(feature = "Console")]
	let Started = Console::Telemetry::Emit::Timestamp::Fn();

	let Outcome = Write_Inner(Store);

	#[cfg(feature = "Console")]
	{
		let Path_Attr = Store.display().to_string();

		let Error = Outcome.as_ref().err().map(|Each| Each.as_str());

		Console::Telemetry::Emit::Traces::Span::Fn(
			"store.open.write",
			"store",
			Started,
			Console::Telemetry::Emit::Timestamp::Fn(),
			&[("store.path", Path_Attr.as_str())],
			Error,
		);
	}

	Outcome
}
