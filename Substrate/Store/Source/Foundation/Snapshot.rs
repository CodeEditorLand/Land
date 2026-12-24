//! # LibraryStore::Foundation::Snapshot: one open, every table in memory
//!
//! ## Contract
//!
//! - `Snapshot::Load` MUST open redb once and load `Service`, `Claim`, and
//!   `Artefact` into one value.
//! - `Emit_Load` MUST open redb once and load the emitter tables (`Rail`,
//!   `Subscription`, `Selection`, `Capability`, `Composition`, `Route`) into
//!   one value.
//! - `Emit_Load_Optional` MUST do the same but return `Ok(None)` when the store
//!   exists without an `Active` selection row (an unseeded/empty store), so
//!   build-script emitters can fall back to compiled-in defaults instead of
//!   failing the build.
//! - An absent store MUST be refused by name, never answered as empty.
//! - A row that does not decode MUST be reported with its table and key, never
//!   skipped.
//!
//! ## Limits
//!
//! - One open per snapshot; derivation works from the snapshot, not repeated
//!   I/O.
//! - Snapshot only; no writes.

/// Every table a consumer usually needs together, loaded once.
pub struct Type {
	pub Services:Vec<Service::Type>,

	pub Claims:Vec<Claim::Type>,

	pub Artefacts:Vec<Publish::Published::Struct>,
}

#[path = "Snapshot/Emit_Load.rs"]
pub mod Emit_Load;

#[path = "Snapshot/Emit_Load_Optional.rs"]
pub mod Emit_Load_Optional;

#[path = "Snapshot/Table_Rows.rs"]
pub mod Table_Rows;

#[path = "Snapshot/Load.rs"]
pub mod Load;

#[path = "Snapshot/Load_Inner.rs"]
pub mod Load_Inner;

#[path = "Snapshot/Emit.rs"]
pub mod Emit;

#[cfg(test)]
mod Test {

	#[test]
	fn Emit_Load_Optional_Returns_None_For_Unseeded_Store() {
		let Path = std::env::temp_dir().join(format!(
			"store-snapshot-unseeded-{}.redb",
			std::process::id()
		));

		let _ = std::fs::remove_file(&Path);

		{
			let Database =
				redb::Database::create(&Path).expect("create empty redb");

			drop(Database);
		}

		let Loaded = Emit_Load_Optional::Fn(&Path).expect("optional load");

		assert!(
			Loaded.is_none(),
			"a store without an Active selection row must yield Ok(None)"
		);

		assert!(
			Emit_Load::Fn(&Path).is_err(),
			"the strict loader keeps refusing an unseeded store"
		);

		let _ = std::fs::remove_file(&Path);
	}

	use super::*;
}

use std::path::Path;

use redb::ReadableDatabase;
use Tabular::Storage::Table;

use crate::Runtime::Ask;
use crate::Workflow::Claim;
use crate::Runtime::Publish;
use crate::Contract::Service;
