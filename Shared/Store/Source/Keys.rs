//! # Store::Keys: the keys of keys
//!
//! ## What this is
//!
//! The `Keys` table: one row per derived key `{ Family, Id, Source }`,
//! collected from the store's own tables - capabilities, compositions, routes,
//! reducers, features, checks, requirements, cfg flags and the Elements those
//! name. It is the key space of the software itself, derived rather than
//! hand-listed.
//!
//! ## Why it exists
//!
//! Every family used to be a hand-kept list somewhere. `Keys::Collect` reads
//! them back from the rows that already exist, so the REPL, the macros and the
//! gates can ask "what keys are there" in one place.
//!
//! ## What it refuses
//!
//! - A key without a family or id: refused at write.
//! - Duplicate ids inside a family: refused by `Collect`.

use std::{collections::BTreeSet, path::Path};

use redb::{ReadableDatabase, ReadableTable};
use serde::{Deserialize, Serialize};

use crate::Table;

/// The record schema this module writes.
pub const SCHEMA:&str = "Land.Knowledge.Key/dev";

/// One derived key.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Type {
	/// `Element` | `Capability` | `Composition` | `Route` | `Reducer` |
	/// `Feature` | `Check` | `Requirement` | `Flag`.
	pub Family:String,

	pub Id:String,

	pub Source:String,
}

impl Type {
	pub fn Key(&self) -> String { format!("{}/{}", self.Family, self.Id) }
}

/// Collect every key family from the tables that already hold them.
pub fn Collect(Store:&Path) -> Result<Vec<Type>, String> {
	let mut Out:Vec<Type> = Vec::new();

	let mut Push = |Family:&str, Id:&str, Source:&str| {
		Out.push(Type {
			Family:Family.to_string(),

			Id:Id.to_string(),

			Source:Source.to_string(),
		});
	};

	let mut Elements:BTreeSet<String> = BTreeSet::new();

	for Each in crate::Capability::Read(Store)? {
		Push("Capability", &Each.Id, "Capability");

		if !Each.Provided_By.is_empty() {
			Elements.insert(Each.Provided_By);
		}
	}

	for Each in crate::Composition::Read(Store)? {
		Push("Composition", &Each.Id, "Composition");
	}

	for Each in crate::Route::Read(Store)? {
		Push("Route", &Each.Command, "Route");
	}

	for Each in crate::Reducer::Read(Store)? {
		Push("Reducer", &Each.Id, "Reducer");

		if !Each.Element.is_empty() {
			Elements.insert(Each.Element);
		}
	}

	for Each in crate::Feature::Read(Store)? {
		Push("Feature", &Each.Id, "Feature");

		if !Each.Element.is_empty() {
			Elements.insert(Each.Element);
		}
	}

	for Each in crate::Check::Read(Store)? {
		Push("Check", &Each.Id, "Check");
	}

	for Each in crate::Requirement::Read(Store)? {
		Push("Requirement", &Each.Key(), "Requirement");
	}

	for Each in crate::Terminal::Read(Store).unwrap_or_default() {
		Push("Terminal", &Each.Id, "Terminal");
	}

	for Each in crate::Need::Read(Store).unwrap_or_default() {
		Push("Need", &Each.Tool, "Need");
	}

	for Each in crate::Subscription::Read(Store)? {
		if Each.Consumer == "Cfg" {
			Push("Flag", &Each.Detail, "Subscription");
		}
	}

	for Each in Elements {
		Push("Element", &Each, "Capability/Reducer/Feature");
	}

	Out.sort_by(|A, B| A.Key().cmp(&B.Key()));

	let mut Seen:BTreeSet<String> = BTreeSet::new();

	for Each in &Out {
		if Each.Family.is_empty() || Each.Id.is_empty() {
			return Err(String::from("a key needs a family and an id"));
		}

		if !Seen.insert(Each.Key()) {
			return Err(format!("duplicate key `{}`", Each.Key()));
		}
	}

	Ok(Out)
}

/// Replace the keys table with the rows.
pub fn Write(Store:&Path, Rows:&[Type]) -> Result<usize, String> {
	let Inner = crate::Open::Write(Store)?;

	let Write = Inner.begin_write().map_err(|Each| format!("{Each}"))?;

	{
		let mut At =
			Write.open_table(Table::Keys).map_err(|Each| format!("{Each}"))?;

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
			if Each.Family.is_empty() || Each.Id.is_empty() {
				return Err(String::from("a key needs a family and an id"));
			}

			let Bytes =
				serde_json::to_vec(Each).map_err(|Each| format!("{Each}"))?;

			At.insert(Each.Key().as_str(), Bytes.as_slice())
				.map_err(|Each| format!("{Each}"))?;
		}
	}

	Write.commit().map_err(|Each| format!("{Each}"))?;

	Ok(Rows.len())
}

/// Every key the store holds, sorted by family then id.
pub fn Read(Store:&Path) -> Result<Vec<Type>, String> {
	let Inner = crate::Open::Read(Store)?;

	let Read = Inner.begin_read().map_err(|Each| format!("{Each}"))?;

	let mut Out:Vec<Type> = Vec::new();

	if let Ok(At) = Read.open_table(Table::Keys) {
		for Each in At.iter().map_err(|Problem| format!("{Problem}"))? {
			let (Key, Bytes) = Each.map_err(|Problem| format!("{Problem}"))?;

			let One:Type =
				serde_json::from_slice(Bytes.value()).map_err(|Problem| {
					format!("key `{}`: {Problem}", Key.value())
				})?;

			Out.push(One);
		}
	}

	Out.sort_by(|A, B| A.Key().cmp(&B.Key()));

	Ok(Out)
}
