//! # Store::Channel: the IPC channels VSCode registers, in the store
//!
//! ## What this is
//!
//! The `Channel` table: one record per registered channel in the pinned
//! upstream source
//! - the channel id, the handler expression, the service the handler is built
//!   from
//! (when one is named), the module, line, file digest and side. The
//! registration mechanism is the producer's knowledge and is passed in with the
//! write.
//!
//! ## Why it exists
//!
//! The IPC component (Mountain's `Track`/`Vine`/`Cocoon` bridge) needs to know
//! what channels VSCode registers and which service each one exposes. That map
//! is in the source; deriving it here replaces the hand-written bridge list
//! with a record.
//!
//! ## What it refuses
//!
//! - A channel without an id: refused at derivation, never stored blank.
//! - A partial write: rows and the projection's metadata are replaced in one
//!   transaction.
//! - A row that does not decode: reported with its key, never skipped.

use std::path::Path;

use redb::{ReadableDatabase, ReadableTable};
use serde::{Deserialize, Serialize};

use crate::Table;

/// The record schema this module writes.
pub const SCHEMA:&str = "Land.Knowledge.Channel/dev";

/// One registered IPC channel.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Type {
	/// The channel id (`registerChannel('id', ...)`).
	pub Id:String,

	/// The handler expression, as source text (trimmed) - the evidence for the
	/// id.
	pub Target:String,

	/// The service the handler is built from, or empty when the handler names
	/// none.
	pub Service:String,

	/// The tree-relative module that registers it.
	pub Module:String,

	/// The line of the registration, as evidence; `None` when unknown.
	pub Line:Option<u32>,

	/// The SHA-256 of the declaring file, as evidence; `None` when unknown.
	pub SourceSha256:Option<String>,

	/// Where it runs: `node`, `browser`, `both`, or `unknown`.
	pub Side:String,

	/// What produced this record.
	pub Derivation:String,
}

impl Type {
	/// The store key: one channel id per module (the same id may be registered
	/// on more than one server in one file).
	pub fn Key(&self) -> String { format!("{}@{}", self.Id, self.Module) }
}

/// Replace the channel table with the records one derivation produced.
pub fn Write(
	Store:&Path,

	Channels:&[Type],

	Scanned:usize,

	Skipped:usize,

	Derivation:&str,

	Projection:&str,
) -> Result<usize, String> {
	let Inner = match redb::Database::open(Store) {
		Ok(Each) => Each,

		Err(_) => {
			redb::Database::create(Store)
				.map_err(|Each| format!("{}: {Each}", Store.display()))?
		},
	};

	let Write = Inner.begin_write().map_err(|Each| format!("{Each}"))?;

	{
		let mut At = Write
			.open_table(Table::Channel)
			.map_err(|Each| format!("{Each}"))?;

		let Keys:Vec<String> = At
			.iter()
			.map_err(|Each| format!("{Each}"))?
			.filter_map(|Each| {
				Each.ok().map(|(Key, _)| Key.value().to_string())
			})
			.collect();

		for Key in Keys {
			At.remove(Key.as_str()).map_err(|Each| format!("{Each}"))?;
		}

		for Each in Channels {
			let Bytes =
				serde_json::to_vec(Each).map_err(|Each| format!("{Each}"))?;

			At.insert(Each.Key().as_str(), Bytes.as_slice())
				.map_err(|Each| format!("{Each}"))?;
		}

		let Metadata = serde_json::json!({
			"Schema":SCHEMA,
			"Scope":"global",
			"Derivation":Derivation,
			"Projection":Projection,
			"Scanned":Scanned,
			"Skipped":Skipped,
		});

		let MetadataBytes =
			serde_json::to_vec(&Metadata).map_err(|Each| format!("{Each}"))?;

		let mut Meta = Write
			.open_table(Table::Metadata)
			.map_err(|Each| format!("{Each}"))?;

		Meta.insert(
			Table::Metadata_For(Projection).as_str(),
			MetadataBytes.as_slice(),
		)
		.map_err(|Each| format!("{Each}"))?;
	}

	Write.commit().map_err(|Each| format!("{Each}"))?;

	Ok(Channels.len())
}

/// Every channel record the store holds, sorted by key.
pub fn Read(Store:&Path) -> Result<Vec<Type>, String> {
	if !Store.is_file() {
		return Err(format!(
			"store absent: `{}` - nothing has published yet",
			Store.display()
		));
	}

	let Inner =
		redb::Database::open(Store).map_err(|Each| format!("{Each}"))?;

	let Read = Inner.begin_read().map_err(|Each| format!("{Each}"))?;

	let mut Out:Vec<Type> = Vec::new();

	if let Ok(At) = Read.open_table(Table::Channel) {
		for Each in At.iter().map_err(|Problem| format!("{Problem}"))? {
			let (Key, Bytes) = Each.map_err(|Problem| format!("{Problem}"))?;

			let One:Type =
				serde_json::from_slice(Bytes.value()).map_err(|Problem| {
					format!("channel `{}`: {Problem}", Key.value())
				})?;

			Out.push(One);
		}
	}

	Out.sort_by(|A, B| A.Key().cmp(&B.Key()));

	Ok(Out)
}
