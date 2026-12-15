//! # Store::Manifest: the expected contents of a composition's compiled binary
//!
//! ## What this is
//!
//! The `Manifest` table: for each composition, the derived `Included` items
//! (routes and capabilities that must be compiled) and `Forbidden` tokens
//! (capability tokens, route ids and handler names that must not appear in that
//! composition's binary). `Scan_Binary` measures a built binary against the
//! forbidden list in Rust, with no external tool.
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

use bbtree::unsync::BBTreeMap;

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
	pub fn Key(&self) -> String { self.Composition.clone() }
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
		let Present =
			crate::Composition::Provides(Composition, &Route.Capability);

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

	Type { Composition:Composition.Id.clone(), Included, Forbidden }
}

/// Measure a binary against forbidden tokens (plain Rust byte scan, no tool).
pub fn Scan_Binary(
	File:&Path,

	Forbidden:&[String],
) -> Result<Vec<String>, String> {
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
	let Inner = crate::Open::Write(Store)?;

	let Write = Inner.begin_write().map_err(|Each| format!("{Each}"))?;

	{
		let mut At = Write
			.open_table(Table::Manifest)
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
			if Each.Composition.is_empty() {
				return Err(String::from("a manifest needs a composition"));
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

	let Inner = crate::Open::Read(Store)?;

	let Read = Inner.begin_read().map_err(|Each| format!("{Each}"))?;

	let Rows = crate::Rows::Bytes(&Read, Table::Manifest)?;

	let mut Out:Vec<Type> = crate::Rows::Parse(Rows, |Key, Bytes| {
		serde_json::from_slice(Bytes).map_err(|Problem| {
			format!("manifest `{}`: {Problem}", Key)
		})
	})?;

	Out.sort_by(|A, B| A.Key().cmp(&B.Key()));

	Ok(Out)
}

/// The measured comparison of a built binary against an expected manifest.
#[derive(Debug, Clone, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub struct Report {
	pub Composition:String,

	pub Binary_Bytes:u64,

	pub Forbidden_Hits:Vec<String>,

	pub Missing_Included:Vec<String>,

	pub Missing_Tokens:Vec<String>,
}

impl Report {
	pub fn Clean(&self) -> bool {
		self.Forbidden_Hits.is_empty()
			&& self.Missing_Included.is_empty()
			&& self.Missing_Tokens.is_empty()
	}
}

fn Contains(Bytes:&[u8], Needle:&str) -> bool {
	let Needle = Needle.as_bytes();

	!Needle.is_empty() && Bytes.windows(Needle.len()).any(|Each| Each == Needle)
}

/// Measure a built binary against a manifest and the capabilities it declares:
/// forbidden tokens must be absent; included route commands and the tokens of
/// included capabilities must be present. Plain Rust byte scan, no external
/// tool.
pub fn Verify(
	Manifest:&Type,

	Capabilities:&[crate::Capability::Type],

	Binary:&Path,
) -> Result<Report, String> {
	let Bytes = std::fs::read(Binary)
		.map_err(|Each| format!("{}: {Each}", Binary.display()))?;

	let Forbidden_Hits:Vec<String> = Manifest
		.Forbidden
		.iter()
		.filter(|Token| Contains(&Bytes, Token))
		.cloned()
		.collect();

	let mut Missing_Included:Vec<String> = Vec::new();

	for Item in &Manifest.Included {
		if let Some(Rest) = Item.strip_prefix("route:") {
			let Command = Rest.split('|').next().unwrap_or("");

			if !Contains(&Bytes, Command) {
				Missing_Included.push(Item.clone());
			}
		}
	}

	let mut Missing_Tokens:Vec<String> = Vec::new();

	for Capability in Capabilities {
		let Included = Manifest
			.Included
			.iter()
			.any(|Each| *Each == format!("cap:{}", Capability.Id));

		if !Included {
			continue;
		}

		for Token in &Capability.Tokens {
			if !Contains(&Bytes, Token) {
				Missing_Tokens.push(Token.clone());
			}
		}
	}

	Ok(Report {
		Composition:Manifest.Composition.clone(),

		Binary_Bytes:Bytes.len() as u64,

		Forbidden_Hits,

		Missing_Included,

		Missing_Tokens,
	})
}

/// Derive a composition's expected manifest from **rail states** (On →
/// included; Off → forbidden, plus the capability's tokens when it is
/// Compiled).
pub fn Derive_From_Rails(
	Composition:&crate::Composition::Type,

	Rails:&[crate::Rail::Type],

	Capabilities:&[crate::Capability::Type],

	Routes:&[crate::Route::Type],
) -> Type {
	let mut Included:Vec<String> = Vec::new();

	let mut Forbidden:Vec<String> = Vec::new();

	// One lookup per rail, not one scan: the loop below asks for a capability
	// or a route by id once for every rail in the composition.
	let Capabilities_By_Id:BBTreeMap<&str, &crate::Capability::Type> =
		Capabilities
			.iter()
			.map(|Each| (Each.Id.as_str(), Each))
			.collect();

	let Routes_By_Command:BBTreeMap<&str, &crate::Route::Type> =
		Routes.iter().map(|Each| (Each.Command.as_str(), Each)).collect();

	for Rail in Rails {
		if let Some(Id) = Rail.Id.strip_prefix("Capability/") {
			if Rail.State == "On" {
				Included.push(format!("cap:{Id}"));
			} else if let Some(Capability) = Capabilities_By_Id.get(Id) {
				if Capability.Compiled {
					Forbidden.push(format!("cap:{Id}"));

					for Token in &Capability.Tokens {
						Forbidden.push(Token.clone());
					}
				}
			}
		} else if let Some(Command) = Rail.Id.strip_prefix("Route/") {
			let Route = Routes_By_Command.get(Command);

			if Rail.State == "On" {
				match Route {
					Some(Route) => {
						Included.push(format!(
							"route:{}|{}",
							Route.Command, Route.Handler
						))
					},

					None => Included.push(format!("route:{Command}")),
				}
			} else {
				Forbidden.push(Command.to_string());

				if let Some(Route) = Route {
					Forbidden.push(Route.Handler.clone());
				}
			}
		}
	}

	Included.sort();

	Included.dedup();

	Forbidden.sort();

	Forbidden.dedup();

	Type { Composition:Composition.Id.clone(), Included, Forbidden }
}
