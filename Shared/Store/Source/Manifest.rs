//! # Store::Manifest: the expected contents of a composition's compiled binary
//!
//! ## What this is
//!
//! The `Manifest` table: for each composition, the derived `Included` items (routes
//! and capabilities that must be compiled) and `Forbidden` tokens (capability tokens,
//! route ids and handler names that must not appear in that composition's binary).
//! `Scan_Binary` measures a built binary against the forbidden list in Rust, with no
//! external tool.
//!
//! ## Why it exists
//!
//! The model knows what was generated; the toolchain decides what survives. The
//! manifest is the expected side of that comparison: generation gates prove we
//! generated absence, `Scan_Binary` proves the build honoured it (or names what
//! leaked).
//!
//! ## What it refuses
//!
//! - A manifest without a composition: refused at write.
//! - A forbidden token found in the binary: named, never summarised away.

use std::path::Path;

use redb::{ReadableDatabase, ReadableTable};
use serde::{Deserialize, Serialize};

use crate::Table;

/// The record schema this module writes.
pub const SCHEMA:&str = "Land.Knowledge.Manifest/dev";

/// One composition's expected compile manifest.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Type {
	pub Composition:String,

	pub Included:Vec<String>,

	pub Forbidden:Vec<String>,
}

impl Type {
	pub fn Key(&self) -> String {
		self.Composition.clone()
	}
}

/// Derive a composition's expected manifest from capabilities and routes.
pub fn Derive(
	Composition:&crate::Composition::Type,
	Capabilities:&[crate::Capability::Type],
	Routes:&[crate::Route::Type],
) -> Type {
	let mut Included:Vec<String> = Vec::new();

	let mut Forbidden:Vec<String> = Vec::new();

	for Capability in Capabilities {
		let Present = crate::Composition::Provides(Composition, &Capability.Id);

		if Present {
			Included.push(format!("cap:{}", Capability.Id));
		} else if Capability.Compiled {
			Forbidden.push(format!("cap:{}", Capability.Id));

			for Token in &Capability.Tokens {
				Forbidden.push(Token.clone());
			}
		}
	}

	for Route in Routes {
		let Present = crate::Composition::Provides(Composition, &Route.Capability);

		if Present {
			Included.push(format!("route:{}|{}", Route.Command, Route.Handler));
		} else {
			Forbidden.push(Route.Command.clone());

			Forbidden.push(Route.Handler.clone());
		}
	}

	Included.sort();

	Included.dedup();

	Forbidden.sort();

	Forbidden.dedup();

	Type {
		Composition:Composition.Id.clone(),

		Included,

		Forbidden,
	}
}

/// Measure a binary against forbidden tokens (plain Rust byte scan, no tool).
pub fn Scan_Binary(File:&Path, Forbidden:&[String]) -> Result<Vec<String>, String> {
	let Bytes = std::fs::read(File)
		.map_err(|Each| format!("{}: {Each}", File.display()))?;

	let mut Hits:Vec<String> = Vec::new();

	for Token in Forbidden {
		if Token.is_empty() {
			continue;
		}

		let Needle = Token.as_bytes();

		if Bytes.windows(Needle.len()).any(|Each| Each == Needle) {
			Hits.push(Token.clone());
		}
	}

	Ok(Hits)
}

/// Replace the manifest table with the rows.
pub fn Write(Store:&Path, Rows:&[Type]) -> Result<usize, String> {
	let Inner = match redb::Database::open(Store) {
		Ok(Each) => Each,

		Err(_) => redb::Database::create(Store)
			.map_err(|Each| format!("{}: {Each}", Store.display()))?,
	};

	let Write = Inner.begin_write().map_err(|Each| format!("{Each}"))?;

	{
		let mut At = Write
			.open_table(Table::Manifest)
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
			if Each.Composition.is_empty() {
				return Err(String::from("a manifest needs a composition"));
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
			Table::Metadata_For("manifests").as_str(),
			MetadataBytes.as_slice(),
		)
		.map_err(|Each| format!("{Each}"))?;
	}

	Write.commit().map_err(|Each| format!("{Each}"))?;

	Ok(Rows.len())
}

/// Every manifest the store holds, sorted by composition.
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

	if let Ok(At) = Read.open_table(Table::Manifest) {
		for Each in At.iter().map_err(|Problem| format!("{Problem}"))? {
			let (Key, Bytes) = Each.map_err(|Problem| format!("{Problem}"))?;

			let One:Type = serde_json::from_slice(Bytes.value())
				.map_err(|Problem| format!("manifest `{}`: {Problem}", Key.value()))?;

			Out.push(One);
		}
	}

	Out.sort_by(|A, B| A.Key().cmp(&B.Key()));

	Ok(Out)
}
