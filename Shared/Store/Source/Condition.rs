//! # Store::Condition: the host conditions the source asks about, in the store
//!
//! ## What this is
//!
//! The `Condition` table: one record per platform/host condition site in the pinned
//! upstream source - `isWindows`, `isMacintosh`, `isLinux`, `isWeb`, `isNative` and
//! `process.platform` - with its module, line, file digest and side.
//!
//! ## Why it exists
//!
//! A variant build (`Product=Headless`, `Host=macOS`, ...) may only keep what its host
//! can reach; the condition sites are the evidence for what is reachable and what is
//! pruned, and an unresolved dynamic condition becomes a refusal, never a guess.
//!
//! ## What it refuses
//!
//! - A condition without a kind or module: refused at derivation.
//! - A row that does not decode: reported with its key, never skipped.

use std::path::Path;

use redb::{ReadableDatabase, ReadableTable};
use serde::{Deserialize, Serialize};

use crate::Table;

/// The record schema this module writes.
pub const SCHEMA:&str = "Land.Knowledge.Condition/dev";

/// One host-condition site.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Type {
	/// `isWindows` | `isMacintosh` | `isLinux` | `isWeb` | `isNative` | `process.platform`.
	pub Kind:String,

	/// The condition expression as written.
	pub Expression:String,

	pub Module:String,

	pub Line:Option<u32>,

	pub SourceSha256:Option<String>,

	pub Side:String,

	pub Derivation:String,
}

impl Type {
	/// The store key: one condition site per module, line and kind.
	pub fn Key(&self) -> String {
		format!("{}:{}:{}", self.Module, self.Line.unwrap_or(0), self.Kind)
	}
}

/// Replace the condition table with the records one derivation produced.
pub fn Write(
	Store:&Path,

	Conditions:&[Type],

	Scanned:usize,

	Skipped:usize,

	Derivation:&str,

	Projection:&str,
) -> Result<usize, String> {
	let Inner = match redb::Database::open(Store) {
		Ok(Each) => Each,

		Err(_) => redb::Database::create(Store)
			.map_err(|Each| format!("{}: {Each}", Store.display()))?,
	};

	let Write = Inner.begin_write().map_err(|Each| format!("{Each}"))?;

	{
		let mut At = Write
			.open_table(Table::Condition)
			.map_err(|Each| format!("{Each}"))?;

		let Keys:Vec<String> = At
			.iter()
			.map_err(|Each| format!("{Each}"))?
			.filter_map(|Each| Each.ok().map(|(Key, _)| Key.value().to_string()))
			.collect();

		for Key in Keys {
			At.remove(Key.as_str()).map_err(|Each| format!("{Each}"))?;
		}

		for Each in Conditions {
			let Bytes = serde_json::to_vec(Each).map_err(|Each| format!("{Each}"))?;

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

	Ok(Conditions.len())
}

/// Every condition record the store holds, sorted by key.
pub fn Read(Store:&Path) -> Result<Vec<Type>, String> {
	if !Store.is_file() {
		return Err(format!(
			"store absent: `{}` - nothing has published yet",
			Store.display()
		));
	}

	let Inner = redb::Database::open(Store).map_err(|Each| format!("{Each}"))?;

	let Read = Inner.begin_read().map_err(|Each| format!("{Each}"))?;

	let mut Out:Vec<Type> = Vec::new();

	if let Ok(At) = Read.open_table(Table::Condition) {
		for Each in At.iter().map_err(|Problem| format!("{Problem}"))? {
			let (Key, Bytes) = Each.map_err(|Problem| format!("{Problem}"))?;

			let One:Type = serde_json::from_slice(Bytes.value())
				.map_err(|Problem| format!("condition `{}`: {Problem}", Key.value()))?;

			Out.push(One);
		}
	}

	Out.sort_by(|A, B| A.Key().cmp(&B.Key()));

	Ok(Out)
}
