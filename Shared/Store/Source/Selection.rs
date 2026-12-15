//! # Store::Selection: the active composition and destination
//!
//! ## What this is
//!
//! `Selection` rows: `{ Id: "Active", Composition, Destination }` - the
//! authored choice of which composition (and destination) the build is for.
//! Switching composition is a record change, not an environment override.
//!
//! ## Why it exists
//!
//! The rails are reduced against the selected composition. Keeping the
//! selection as a row means the same single source drives rails, cfg flags,
//! routes and the manifest, and the selection is visible to the REPL, the
//! emulator and the build alike.
//!
//! ## What it refuses
//!
//! - A selection without a composition: refused at write.
//! - Reading when no selection exists: an explicit error naming the absent row.

use std::path::Path;

use redb::{ReadableDatabase, ReadableTable};
use serde::{Deserialize, Serialize};

use crate::Table;

/// The record schema this module writes.
pub const SCHEMA:&str = "Land.Knowledge.Selection/dev";

/// One selection row.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Type {
	pub Id:String,

	pub Composition:String,

	pub Destination:String,
}

impl Type {
	pub fn Key(&self) -> String { self.Id.clone() }
}

/// The authored default selection.
pub fn Defaults() -> Vec<Type> {
	vec![Type {
		Id:String::from("Active"),

		Composition:String::from("Desktop+Sky"),

		Destination:String::from("Desktop"),
	}]
}

/// Replace the selection table with the rows.
pub fn Write(Store:&Path, Rows:&[Type]) -> Result<usize, String> {
	let Inner = crate::Open::Write(Store)?;

	let Write = Inner.begin_write().map_err(|Each| format!("{Each}"))?;

	{
		let mut At = Write
			.open_table(Table::Selection)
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

		for Each in Rows {
			if Each.Id.is_empty() || Each.Composition.is_empty() {
				return Err(String::from(
					"a selection needs an id and a composition",
				));
			}

			let Bytes =
				serde_json::to_vec(Each).map_err(|Each| format!("{Each}"))?;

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
			Table::Metadata_For("selections").as_str(),
			MetadataBytes.as_slice(),
		)
		.map_err(|Each| format!("{Each}"))?;
	}

	Write.commit().map_err(|Each| format!("{Each}"))?;

	Ok(Rows.len())
}

/// Every selection the store holds, sorted by id.
pub fn Read(Store:&Path) -> Result<Vec<Type>, String> {
	let Inner = crate::Open::Read(Store)?;

	let Read = Inner.begin_read().map_err(|Each| format!("{Each}"))?;

	let mut Out:Vec<Type> = Vec::new();

	if let Ok(At) = Read.open_table(Table::Selection) {
		for Each in At.iter().map_err(|Problem| format!("{Problem}"))? {
			let (Key, Bytes) = Each.map_err(|Problem| format!("{Problem}"))?;

			let One:Type =
				serde_json::from_slice(Bytes.value()).map_err(|Problem| {
					format!("selection `{}`: {Problem}", Key.value())
				})?;

			Out.push(One);
		}
	}

	Out.sort_by(|A, B| A.Key().cmp(&B.Key()));

	Ok(Out)
}

/// The active selection, or an explicit error naming the absent row.
pub fn Active(Store:&Path) -> Result<Type, String> {
	let Rows = Read(Store)?;

	Rows.into_iter().find(|Each| Each.Id == "Active").ok_or_else(|| {
		String::from(
			"no `Active` selection row: run `store select <store> \
			 <composition>`",
		)
	})
}
