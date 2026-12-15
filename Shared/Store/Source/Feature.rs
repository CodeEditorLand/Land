//! # Store::Feature: a capability as an Element-owned unit
//!
//! ## What this is
//!
//! `Feature` rows: `{ Id, Element, Capability, Reducer, Macro, Checks, Rails }` - one
//! authored row per feature tying together the capability, the reducer that reduces
//! it, the macro that expands it and the rails it owns.
//!
//! ## Why it exists
//!
//! A feature is more than a capability id: it names its owner, its reducer, its macro
//! and its checks. The REPL and the gates read features from the store; the
//! implementation stays in the Element.
//!
//! ## What it refuses
//!
//! - A feature without an id, element or capability: refused at write.

use std::path::Path;

use redb::{ReadableDatabase, ReadableTable};
use serde::{Deserialize, Serialize};

use crate::Table;

/// The record schema this module writes.
pub const SCHEMA:&str = "Land.Knowledge.Feature/dev";

/// One feature.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Type {
	pub Id:String,

	pub Element:String,

	pub Capability:String,

	pub Reducer:String,

	pub Macro:String,

	pub Checks:Vec<String>,

	pub Rails:Vec<String>,
}

impl Type {
	pub fn Key(&self) -> String {
		self.Id.clone()
	}
}

/// The authored features.
pub fn Defaults() -> Vec<Type> {
	vec![Type {
		Id:String::from("CommandRelay"),

		Element:String::from("Mountain"),

		Capability:String::from("CommandRelay"),

		Reducer:String::from("Rail::Reduce"),

		Macro:String::from("Mountain/Macro"),

		Checks:vec![String::from("Rails_Current")],

		Rails:vec![
			String::from("Capability/CommandRelay"),
			String::from("Route/workbench.action.closeActiveEditor"),
		],
	},
	Type {
		Id:String::from("DocumentService"),

		Element:String::from("Mountain"),

		Capability:String::from("DocumentService"),

		Reducer:String::from("Rail::Reduce"),

		Macro:String::from("Mountain/Macro"),

		Checks:vec![String::from("Rails_Current")],

		Rails:vec![String::from("Capability/DocumentService")],
	},
	Type {
		Id:String::from("Window"),

		Element:String::from("Mountain"),

		Capability:String::from("Window"),

		Reducer:String::from("Rail::Reduce"),

		Macro:String::from("Mountain/Macro"),

		Checks:vec![String::from("Rails_Current")],

		Rails:vec![String::from("Capability/Window")],
	}]
}

/// Replace the feature table with the rows.
pub fn Write(Store:&Path, Rows:&[Type]) -> Result<usize, String> {
	let Inner = crate::Open::Write(Store)?;

	let Write = Inner.begin_write().map_err(|Each| format!("{Each}"))?;

	{
		let mut At = Write
			.open_table(Table::Feature)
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
			if Each.Id.is_empty() || Each.Element.is_empty() || Each.Capability.is_empty() {
				return Err(String::from("a feature needs an id, an element and a capability"));
			}

			let Bytes = serde_json::to_vec(Each).map_err(|Each| format!("{Each}"))?;

			At.insert(Each.Key().as_str(), Bytes.as_slice())
				.map_err(|Each| format!("{Each}"))?;
		}
	}

	Write.commit().map_err(|Each| format!("{Each}"))?;

	Ok(Rows.len())
}

/// Every feature the store holds, sorted by id.
pub fn Read(Store:&Path) -> Result<Vec<Type>, String> {
	let Inner = crate::Open::Read(Store)?;

	let Read = Inner.begin_read().map_err(|Each| format!("{Each}"))?;

	let mut Out:Vec<Type> = Vec::new();

	if let Ok(At) = Read.open_table(Table::Feature) {
		for Each in At.iter().map_err(|Problem| format!("{Problem}"))? {
			let (Key, Bytes) = Each.map_err(|Problem| format!("{Problem}"))?;

			let One:Type = serde_json::from_slice(Bytes.value())
				.map_err(|Problem| format!("feature `{}`: {Problem}", Key.value()))?;

			Out.push(One);
		}
	}

	Out.sort_by(|A, B| A.Key().cmp(&B.Key()));

	Ok(Out)
}
