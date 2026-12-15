//! # Store::Composition: which capabilities a build composition provides
//!
//! ## What this is
//!
//! The `Composition` table: one authored row per composition (`Desktop+Sky`,
//! `Headless`, ...) listing the capabilities it provides. A composition selects which
//! generated cfg flags are on, which routes are compiled and which tokens are
//! forbidden in its binary.
//!
//! ## Why it exists
//!
//! "Not necessary at all" is a property of a composition, not of the source. As a
//! record, the selected composition is the single input to cfg generation, route
//! tables and the expected compile manifest.
//!
//! ## What it refuses
//!
//! - A composition without an id: refused at write.
//! - A row that does not decode: reported with its key, never skipped.

use std::path::Path;

use redb::{ReadableDatabase, ReadableTable};
use serde::{Deserialize, Serialize};

use crate::Table;

/// The record schema this module writes.
pub const SCHEMA:&str = "Land.Knowledge.Composition/dev";

/// One build composition.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Type {
	pub Id:String,

	pub Capabilities:Vec<String>,
}

impl Type {
	pub fn Key(&self) -> String {
		self.Id.clone()
	}
}

/// The authored compositions.
pub fn Defaults() -> Vec<Type> {
	vec![
		Type {
			Id:String::from("Desktop+Sky"),

			Capabilities:vec![
				String::from("CommandRelay"),
				String::from("Window"),
				String::from("DocumentService"),
			],
		},
		Type {
			Id:String::from("Headless"),

			Capabilities:vec![String::from("DocumentService")],
		},
	]
}

/// Replace the composition table with the rows.
pub fn Write(Store:&Path, Rows:&[Type]) -> Result<usize, String> {
	let Inner = match redb::Database::open(Store) {
		Ok(Each) => Each,

		Err(_) => redb::Database::create(Store)
			.map_err(|Each| format!("{}: {Each}", Store.display()))?,
	};

	let Write = Inner.begin_write().map_err(|Each| format!("{Each}"))?;

	{
		let mut At = Write
			.open_table(Table::Composition)
			.map_err(|Each| format!("{Each}"))?;

		let Keys:Vec<String> = At
			.iter()
			.map_err(|Each| format!("{Each}"))?
			.filter_map(|Each| Each.ok().map(|(Key, _)| Key.value().to_string()))
			.collect();

		for Key in Keys {
			At.remove(Key.as_str()).map_err(|Each| format!("{Each}"))?;
		}

		for Each in Rows {
			if Each.Id.is_empty() {
				return Err(String::from("a composition needs an id"));
			}

			let Bytes = serde_json::to_vec(Each).map_err(|Each| format!("{Each}"))?;

			At.insert(Each.Key().as_str(), Bytes.as_slice())
				.map_err(|Each| format!("{Each}"))?;
		}

		let Metadata = serde_json::json!({
			"Schema":SCHEMA,
			"Scope":"global",
		});

		let MetadataBytes =
			serde_json::to_vec(&Metadata).map_err(|Each| format!("{Each}"))?;

		let mut Meta = Write
			.open_table(Table::Metadata)
			.map_err(|Each| format!("{Each}"))?;

		Meta.insert(
			Table::Metadata_For("compositions").as_str(),
			MetadataBytes.as_slice(),
		)
		.map_err(|Each| format!("{Each}"))?;
	}

	Write.commit().map_err(|Each| format!("{Each}"))?;

	Ok(Rows.len())
}

/// Every composition the store holds, sorted by id.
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

	if let Ok(At) = Read.open_table(Table::Composition) {
		for Each in At.iter().map_err(|Problem| format!("{Problem}"))? {
			let (Key, Bytes) = Each.map_err(|Problem| format!("{Problem}"))?;

			let One:Type = serde_json::from_slice(Bytes.value())
				.map_err(|Problem| format!("composition `{}`: {Problem}", Key.value()))?;

			Out.push(One);
		}
	}

	Out.sort_by(|A, B| A.Key().cmp(&B.Key()));

	Ok(Out)
}

/// Whether a composition provides a capability.
pub fn Provides(Composition:&Type, Capability:&str) -> bool {
	Capability.is_empty() || Composition.Capabilities.iter().any(|Each| Each == Capability)
}
