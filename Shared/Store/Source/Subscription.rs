//! # Store::Subscription: who listens to a rail
//!
//! ## What this is
//!
//! `Subscription` rows: `{ Id, Rail, Consumer, Detail }` - a declared
//! subscriber to a rail stop. `Consumer: Cfg` means `Detail` is the cfg flag
//! (`land_cap_command_relay`) emitted when the rail is `On`; other consumers
//! are `Projection`, `Gate`, `Build`, `Agent`.
//!
//! ## Why it exists
//!
//! The cfg flag is not a special case: it is a subscriber like any other. The
//! build script, the emulator, projections and gates all read the same rails
//! and the same subscription rows, so they cannot disagree about what is on.
//!
//! ## What it refuses
//!
//! - A subscription without a rail or consumer: refused at write.
//! - A `Cfg` subscription without a flag name: refused at write.

use std::path::Path;

use redb::{ReadableDatabase, ReadableTable};
use serde::{Deserialize, Serialize};

use crate::Table;

/// The record schema this module writes.
pub const SCHEMA:&str = "Land.Knowledge.Subscription/dev";

/// One subscriber to one rail.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Type {
	pub Id:String,

	pub Rail:String,

	/// `Cfg` | `Projection` | `Gate` | `Build` | `Agent`.
	pub Consumer:String,

	/// The cfg flag for `Cfg`, the target name otherwise.
	pub Detail:String,
}

impl Type {
	pub fn Key(&self) -> String { self.Id.clone() }
}

/// The authored subscriptions for the current rails.
pub fn Defaults() -> Vec<Type> {
	vec![
		Type {
			Id:String::from("cfg:CommandRelay"),

			Rail:String::from("Capability/CommandRelay"),

			Consumer:String::from("Cfg"),

			Detail:String::from("land_cap_command_relay"),
		},
		Type {
			Id:String::from("projection:Rails"),

			Rail:String::from("Capability/CommandRelay"),

			Consumer:String::from("Projection"),

			Detail:String::from("Rails.md"),
		},
	]
}

/// Replace the subscription table with the rows.
pub fn Write(Store:&Path, Rows:&[Type]) -> Result<usize, String> {
	let Inner = crate::Open::Write(Store)?;

	let Write = Inner.begin_write().map_err(|Each| format!("{Each}"))?;

	{
		let mut At = Write
			.open_table(Table::Subscription)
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
			if Each.Id.is_empty()
				|| Each.Rail.is_empty()
				|| Each.Consumer.is_empty()
			{
				return Err(format!(
					"a subscription needs id, rail and consumer (got `{}` / \
					 `{}` / `{}`)",
					Each.Id, Each.Rail, Each.Consumer
				));
			}

			if Each.Consumer == "Cfg" && Each.Detail.is_empty() {
				return Err(format!(
					"subscription `{}` is Cfg but has no flag",
					Each.Id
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
			Table::Metadata_For("subscriptions").as_str(),
			MetadataBytes.as_slice(),
		)
		.map_err(|Each| format!("{Each}"))?;
	}

	Write.commit().map_err(|Each| format!("{Each}"))?;

	Ok(Rows.len())
}

/// Every subscription the store holds, sorted by id.
pub fn Read(Store:&Path) -> Result<Vec<Type>, String> {
	let Inner = crate::Open::Read(Store)?;

	let Read = Inner.begin_read().map_err(|Each| format!("{Each}"))?;

	let mut Out:Vec<Type> = Vec::new();

	if let Ok(At) = Read.open_table(Table::Subscription) {
		for Each in At.iter().map_err(|Problem| format!("{Problem}"))? {
			let (Key, Bytes) = Each.map_err(|Problem| format!("{Problem}"))?;

			let One:Type =
				serde_json::from_slice(Bytes.value()).map_err(|Problem| {
					format!("subscription `{}`: {Problem}", Key.value())
				})?;

			Out.push(One);
		}
	}

	Out.sort_by(|A, B| A.Key().cmp(&B.Key()));

	Ok(Out)
}
