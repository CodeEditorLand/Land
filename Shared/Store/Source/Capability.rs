//! # Store::Capability: what a composition can provide, and whether it compiles in
//!
//! ## What this is
//!
//! The `Capability` table: one authored row per capability - who provides it, whether
//! absence means **compiled out** (`Compiled: true`) or only runtime-gated, the cfg
//! feature name, and the tokens (strings/symbols) that must not appear in a binary
//! where the capability is absent.
//!
//! ## Why it exists
//!
//! A capability absent from a composition must be absent from the compiled artefact,
//! not just skipped at runtime. The record is the constraint: generated cfg flags,
//! per-capability route tables and the expected compile manifest all derive from it.
//!
//! ## What it refuses
//!
//! - A capability without an id or a provider: refused at write.
//! - `Compiled: true` without a feature: a capability that cannot be cfg-gated is
//!   refused rather than silently runtime-gated.

use std::path::Path;

use redb::{ReadableDatabase, ReadableTable};
use serde::{Deserialize, Serialize};

use crate::Table;

/// The record schema this module writes.
pub const SCHEMA:&str = "Land.Knowledge.Capability/dev";

/// One capability a composition may provide.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Type {
	pub Id:String,

	pub Provided_By:String,

	/// `true`: absent => compiled out (cfg-gated); `false`: runtime-gated only.
	pub Compiled:bool,

	/// The cfg feature name (`land_cap_<feature>`), empty when `Compiled: false`.
	pub Feature:String,

	/// Strings/symbols that must not appear in a binary without this capability.
	pub Tokens:Vec<String>,
}

impl Type {
	pub fn Key(&self) -> String {
		self.Id.clone()
	}
}

/// The authored capabilities of the current compositions.
pub fn Defaults() -> Vec<Type> {
	vec![
		Type {
			Id:String::from("CommandRelay"),

			Provided_By:String::from("Sky"),

			Compiled:true,

			Feature:String::from("command_relay"),

			Tokens:vec![
				String::from("sky://command/execute"),
				String::from("CommandRelay"),
				String::from("SkyCommandRelay"),
				String::from("CloseDocument"),
			],
		},
		Type {
			Id:String::from("Window"),

			Provided_By:String::from("Mountain"),

			Compiled:false,

			Feature:String::new(),

			Tokens:Vec::new(),
		},
		Type {
			Id:String::from("DocumentService"),

			Provided_By:String::from("Mountain"),

			Compiled:false,

			Feature:String::new(),

			Tokens:Vec::new(),
		},
	]
}

/// Replace the capability table with the rows.
pub fn Write(Store:&Path, Rows:&[Type]) -> Result<usize, String> {
	let Inner = match redb::Database::open(Store) {
		Ok(Each) => Each,

		Err(_) => redb::Database::create(Store)
			.map_err(|Each| format!("{}: {Each}", Store.display()))?,
	};

	let Write = Inner.begin_write().map_err(|Each| format!("{Each}"))?;

	{
		let mut At = Write
			.open_table(Table::Capability)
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
			if Each.Id.is_empty() || Each.Provided_By.is_empty() {
				return Err(format!(
					"a capability needs an id and a provider (got `{}` / `{}`)",
					Each.Id, Each.Provided_By
				));
			}

			if Each.Compiled && Each.Feature.is_empty() {
				return Err(format!(
					"capability `{}` is Compiled but has no cfg feature",
					Each.Id
				));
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
			Table::Metadata_For("capabilities").as_str(),
			MetadataBytes.as_slice(),
		)
		.map_err(|Each| format!("{Each}"))?;
	}

	Write.commit().map_err(|Each| format!("{Each}"))?;

	Ok(Rows.len())
}

/// Every capability the store holds, sorted by id.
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

	if let Ok(At) = Read.open_table(Table::Capability) {
		for Each in At.iter().map_err(|Problem| format!("{Problem}"))? {
			let (Key, Bytes) = Each.map_err(|Problem| format!("{Problem}"))?;

			let One:Type = serde_json::from_slice(Bytes.value())
				.map_err(|Problem| format!("capability `{}`: {Problem}", Key.value()))?;

			Out.push(One);
		}
	}

	Out.sort_by(|A, B| A.Key().cmp(&B.Key()));

	Ok(Out)
}
