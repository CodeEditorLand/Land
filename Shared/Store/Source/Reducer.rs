//! # Store::Reducer: the registered reducers and what they read and write
//!
//! ## What this is
//!
//! `Reducer` rows: `{ Id, Element, Kind: Derive | Reduce, Reads, Writes }` - the
//! registry of reducers, global access metadata while the implementation lives in the
//! Element that owns it.
//!
//! ## Why it exists
//!
//! The REPL, the dispatcher and the gates list reducers from the store instead of
//! hard-coding them. `Kind::Derive` reads source and writes records; `Kind::Reduce`
//! reads records and writes state (rails, manifests, diagnostics).
//!
//! ## What it refuses
//!
//! - A reducer without an id or element: refused at write.

use std::path::Path;

use redb::{ReadableDatabase, ReadableTable};
use serde::{Deserialize, Serialize};

use crate::Table;

/// The record schema this module writes.
pub const SCHEMA:&str = "Land.Knowledge.Reducer/dev";

/// One registered reducer.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Type {
	pub Id:String,

	pub Element:String,

	/// `Derive` | `Reduce`.
	pub Kind:String,

	pub Reads:Vec<String>,

	pub Writes:Vec<String>,
}

impl Type {
	pub fn Key(&self) -> String {
		self.Id.clone()
	}
}

/// The reducers the kernel runs today.
pub fn Defaults() -> Vec<Type> {
	let Row = |Id:&str, Element:&str, Kind:&str, Reads:&[&str], Writes:&[&str]| Type {
		Id:Id.to_string(),

		Element:Element.to_string(),

		Kind:Kind.to_string(),

		Reads:Reads.iter().map(|Each| Each.to_string()).collect(),

		Writes:Writes.iter().map(|Each| Each.to_string()).collect(),
	};

	vec![
		Row(
			"Rail::Reduce",
			"Store",
			"Reduce",
			&["Rail", "Capability", "Composition", "Route", "Selection"],
			&["Rail", "Touch", "Reduction"],
		),
		Row(
			"Manifest::Derive_From_Rails",
			"Store",
			"Reduce",
			&["Rail", "Capability", "Route", "Composition"],
			&["Manifest"],
		),
		Row(
			"Check::Run",
			"Store",
			"Reduce",
			&["Rail", "Capability", "Composition", "Route", "Selection", "Subscription", "Manifest"],
			&["Diagnostic"],
		),
		Row(
			"Rest/Scan",
			"Rest",
			"Derive",
			&["Source"],
			&["Service", "Channel", "Schema", "Proxy", "Condition", "Command"],
		),
		Row(
			"Rest/Model",
			"Rest",
			"Derive",
			&["Service", "Channel", "Schema", "Proxy", "Condition", "Command"],
			&["Requirement", "Receipt", "Model"],
		),
	]
}

/// Replace the reducer table with the rows.
pub fn Write(Store:&Path, Rows:&[Type]) -> Result<usize, String> {
	let Inner = crate::Open::Write(Store)?;

	let Write = Inner.begin_write().map_err(|Each| format!("{Each}"))?;

	{
		let mut At = Write
			.open_table(Table::Reducer)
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
			if Each.Id.is_empty() || Each.Element.is_empty() {
				return Err(String::from("a reducer needs an id and an element"));
			}

			let Bytes = serde_json::to_vec(Each).map_err(|Each| format!("{Each}"))?;

			At.insert(Each.Key().as_str(), Bytes.as_slice())
				.map_err(|Each| format!("{Each}"))?;
		}
	}

	Write.commit().map_err(|Each| format!("{Each}"))?;

	Ok(Rows.len())
}

/// Every reducer the store holds, sorted by id.
pub fn Read(Store:&Path) -> Result<Vec<Type>, String> {
	let Inner = crate::Open::Read(Store)?;

	let Read = Inner.begin_read().map_err(|Each| format!("{Each}"))?;

	let mut Out:Vec<Type> = Vec::new();

	if let Ok(At) = Read.open_table(Table::Reducer) {
		for Each in At.iter().map_err(|Problem| format!("{Problem}"))? {
			let (Key, Bytes) = Each.map_err(|Problem| format!("{Problem}"))?;

			let One:Type = serde_json::from_slice(Bytes.value())
				.map_err(|Problem| format!("reducer `{}`: {Problem}", Key.value()))?;

			Out.push(One);
		}
	}

	Out.sort_by(|A, B| A.Key().cmp(&B.Key()));

	Ok(Out)
}
