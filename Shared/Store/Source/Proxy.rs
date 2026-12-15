//! # Store::Proxy: the extension-host RPC proxies VSCode declares, in the store
//!
//! ## What this is
//!
//! The `Proxy` table: one record per `createProxyIdentifier<Shape>('Name')` declaration
//! in the pinned upstream source - the proxy name, the shape interface it names, the
//! module, line, file digest and side.
//!
//! ## Why it exists
//!
//! The extension-host RPC surface (ext host <-> main thread) is what `Vine.proto` and
//! the IPC component mirror. Deriving the 173 proxy identifiers from source replaces
//! hand-written lists and lets a coverage check compare the proto against the source.
//!
//! ## What it refuses
//!
//! - A proxy without a name: refused at derivation.
//! - A row that does not decode: reported with its key, never skipped.

use std::path::Path;

use redb::{ReadableDatabase, ReadableTable};
use serde::{Deserialize, Serialize};

use crate::Table;

/// The record schema this module writes.
pub const SCHEMA:&str = "Land.Knowledge.Proxy/dev";

/// One extension-host RPC proxy.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Type {
	/// The proxy name (`createProxyIdentifier('MainThreadX')`).
	pub Id:String,

	/// The shape interface named in the type argument, or empty when absent.
	pub Interface:String,

	pub Module:String,

	pub Line:Option<u32>,

	pub SourceSha256:Option<String>,

	pub Side:String,

	pub Derivation:String,
}

impl Type {
	/// The store key: one proxy name per module.
	pub fn Key(&self) -> String {
		format!("{}@{}", self.Id, self.Module)
	}
}

/// Replace the proxy table with the records one derivation produced.
pub fn Write(
	Store:&Path,

	Proxies:&[Type],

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
			.open_table(Table::Proxy)
			.map_err(|Each| format!("{Each}"))?;

		let Keys:Vec<String> = At
			.iter()
			.map_err(|Each| format!("{Each}"))?
			.filter_map(|Each| Each.ok().map(|(Key, _)| Key.value().to_string()))
			.collect();

		for Key in Keys {
			At.remove(Key.as_str()).map_err(|Each| format!("{Each}"))?;
		}

		for Each in Proxies {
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

	Ok(Proxies.len())
}

/// Every proxy record the store holds, sorted by key.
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

	if let Ok(At) = Read.open_table(Table::Proxy) {
		for Each in At.iter().map_err(|Problem| format!("{Problem}"))? {
			let (Key, Bytes) = Each.map_err(|Problem| format!("{Problem}"))?;

			let One:Type = serde_json::from_slice(Bytes.value())
				.map_err(|Problem| format!("proxy `{}`: {Problem}", Key.value()))?;

			Out.push(One);
		}
	}

	Out.sort_by(|A, B| A.Key().cmp(&B.Key()));

	Ok(Out)
}
