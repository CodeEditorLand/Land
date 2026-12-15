//! # Store::Route: who owns a command and what a composition needs to serve it
//!
//! ## What this is
//!
//! The `Route` table: authored rows mapping a derived command id to its
//! handler, the owner of the behaviour (Mountain, Sky, Cocoon, ...) and the
//! capability the composition must provide (e.g. `CommandRelay`) for the route
//! to be registered.
//!
//! ## Why it exists
//!
//! The command catalogue is derived (`Store::Command`); what an Element *does*
//! with a command is an authored decision. As records, registration and absence
//! become generated from data: a route whose capability is absent from a
//! composition is not registered (the caller sees "command not found"), never a
//! no-op claiming success.
//!
//! ## What it refuses
//!
//! - A route without a command, a handler or an owner: refused at write.
//! - A row that does not decode: reported with its key, never skipped.

use std::path::Path;

use redb::{ReadableDatabase, ReadableTable};
use serde::{Deserialize, Serialize};

use crate::Table;

/// The record schema this module writes.
pub const SCHEMA:&str = "Land.Knowledge.Route/dev";

/// One authored route: command id -> handler, owner, required capability.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Type {
	/// The derived command id this route serves.
	pub Command:String,

	/// The handler name in the Element (semantic, never a command id).
	pub Handler:String,

	/// Who owns the behaviour: `Mountain` | `Sky` | `Cocoon` | ...
	pub Owner:String,

	/// The capability the composition must provide, or empty when always
	/// present.
	pub Capability:String,

	/// `Routed` | `Stub` | `Refused`.
	pub State:String,
}

impl Type {
	/// The store key: one route per command id.
	pub fn Key(&self) -> String { self.Command.clone() }
}

/// The authored routes for Mountain's command surface.
pub fn Defaults() -> Vec<Type> {
	let Rows:&[(&str, &str, &str, &str, &str)] = &[
		(
			"workbench.action.files.openFile",
			"OpenFile",
			"Mountain",
			"",
			"Routed",
		),
		(
			"workbench.action.files.save",
			"SaveDocument",
			"Mountain",
			"",
			"Routed",
		),
		(
			"editor.action.formatDocument",
			"FormatDocument",
			"Mountain",
			"",
			"Routed",
		),
		(
			"workbench.action.reloadWindow",
			"ReloadWindow",
			"Mountain",
			"",
			"Routed",
		),
		(
			"workbench.action.openWalkthrough",
			"OpenWalkthrough",
			"Mountain",
			"",
			"Stub",
		),
		("setContext", "SetContext", "Mountain", "", "Routed"),
		("vscode.open", "VscodeOpen", "Mountain", "", "Routed"),
		("vscode.openFolder", "VscodeOpen", "Mountain", "", "Routed"),
		(
			"workbench.action.closeActiveEditor",
			"CloseDocument",
			"Sky",
			"CommandRelay",
			"Routed",
		),
	];

	Rows.iter()
		.map(|(Command, Handler, Owner, Capability, State)| {
			Type {
				Command:Command.to_string(),

				Handler:Handler.to_string(),

				Owner:Owner.to_string(),

				Capability:Capability.to_string(),

				State:State.to_string(),
			}
		})
		.collect()
}

/// Replace the route table with the rows (authored defaults or decisions).
pub fn Write(Store:&Path, Rows:&[Type]) -> Result<usize, String> {
	let Inner = crate::Open::Write(Store)?;

	let Write = Inner.begin_write().map_err(|Each| format!("{Each}"))?;

	{
		let mut At =
			Write.open_table(Table::Route).map_err(|Each| format!("{Each}"))?;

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
			if Each.Command.is_empty()
				|| Each.Handler.is_empty()
				|| Each.Owner.is_empty()
			{
				return Err(format!(
					"a route needs a command, a handler and an owner (got \
					 `{}` / `{}` / `{}`)",
					Each.Command, Each.Handler, Each.Owner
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
			Table::Metadata_For("routes").as_str(),
			MetadataBytes.as_slice(),
		)
		.map_err(|Each| format!("{Each}"))?;
	}

	Write.commit().map_err(|Each| format!("{Each}"))?;

	Ok(Rows.len())
}

/// Every route the store holds, sorted by command id.
pub fn Read(Store:&Path) -> Result<Vec<Type>, String> {
	if !Store.is_file() {
		return Err(format!(
			"store absent: `{}` - nothing has published yet",
			Store.display()
		));
	}

	let Inner = crate::Open::Read(Store)?;

	let Read = Inner.begin_read().map_err(|Each| format!("{Each}"))?;

	let mut Out:Vec<Type> = Vec::new();

	if let Ok(At) = Read.open_table(Table::Route) {
		for Each in At.iter().map_err(|Problem| format!("{Problem}"))? {
			let (Key, Bytes) = Each.map_err(|Problem| format!("{Problem}"))?;

			let One:Type =
				serde_json::from_slice(Bytes.value()).map_err(|Problem| {
					format!("route `{}`: {Problem}", Key.value())
				})?;

			Out.push(One);
		}
	}

	Out.sort_by(|A, B| A.Key().cmp(&B.Key()));

	Ok(Out)
}
