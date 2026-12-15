//! # Store::Rail: rail states and their reducer journal
//!
//! ## What this is
//!
//! `Rail` rows: `{ Id, State: On|Off, Seq, Digest }` for every capability
//! (`Capability/<Id>`) and route (`Route/<Command>`). `Touch` rows record each
//! state change `{ Rail, By, Event, State, Seq }` - the reducer journal,
//! append-only and idempotent (a rail whose state did not change gets no
//! touch).
//!
//! ## Why it exists
//!
//! cfg is a stop on a rail: `Rail::Reduce` is the pure reducer from
//! `Capability`, `Composition`, `Route` and `Selection` records to rail states;
//! subscribers (cfg flags, projections, gates, the build) read the rails.
//! `Unknown` is never produced by the reducer - a missing composition is an
//! error, not a silent Off.
//!
//! ## What it refuses
//!
//! - A rail without an id: refused at write.
//! - Reducing for an unknown composition: refused by name.

use std::path::Path;

use redb::{ReadableDatabase, ReadableTable};
use serde::{Deserialize, Serialize};

use crate::Table;

/// The record schema this module writes.
pub const SCHEMA:&str = "Land.Knowledge.Rail/dev";

/// One rail stop.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Type {
	pub Id:String,

	/// `On` | `Off`.
	pub State:String,

	pub Seq:u64,

	pub Digest:String,
}

impl Type {
	pub fn Key(&self) -> String { self.Id.clone() }
}

/// One reducer touch: a rail whose state changed.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Touch {
	pub Rail:String,

	/// The reducer that touched the rail.
	pub By:String,

	pub Event:String,

	pub State:String,

	pub Seq:u64,
}

impl Touch {
	pub fn Key(&self) -> String { format!("{}#{}", self.Rail, self.Seq) }
}

fn Rail_Of(Id:&str, State:&str, Seq:u64) -> Type {
	let Digest = crate::Model::Digest_Of(&format!("{Id}|{State}"));

	Type { Id:Id.to_string(), State:State.to_string(), Seq, Digest }
}

/// The pure reducer: rails and touches from capabilities, compositions, routes
/// and the active composition. Idempotent: only rails whose state changed
/// produce a touch.
pub fn Reduce(
	Capabilities:&[crate::Capability::Type],

	Compositions:&[crate::Composition::Type],

	Routes:&[crate::Route::Type],

	Active:&str,

	Existing:&[Type],
) -> Result<(Vec<Type>, Vec<Touch>), String> {
	let Composition = Compositions
		.iter()
		.find(|Each| Each.Id == Active)
		.ok_or_else(|| format!("composition `{Active}` is absent"))?;

	let mut Desired:Vec<Type> = Vec::new();

	for Capability in Capabilities {
		let Present = crate::Composition::Provides(Composition, &Capability.Id);

		Desired.push(Rail_Of(
			&format!("Capability/{}", Capability.Id),
			if Present { "On" } else { "Off" },
			0,
		));
	}

	for Route in Routes {
		let Present =
			crate::Composition::Provides(Composition, &Route.Capability)
				&& Route.State != "Refused";

		Desired.push(Rail_Of(
			&format!("Route/{}", Route.Command),
			if Present { "On" } else { "Off" },
			0,
		));
	}

	let mut Rails:Vec<Type> = Vec::new();

	let mut Touches:Vec<Touch> = Vec::new();

	for mut One in Desired {
		let Previous = Existing.iter().find(|Each| Each.Id == One.Id);

		let Changed = match Previous {
			Some(Before) => Before.State != One.State,

			None => true,
		};

		let Seq = match Previous {
			Some(Before) if !Changed => Before.Seq,

			Some(Before) => Before.Seq + 1,

			None => 1,
		};

		One.Seq = Seq;

		One.Digest =
			crate::Model::Digest_Of(&format!("{}|{}", One.Id, One.State));

		if Changed {
			Touches.push(Touch {
				Rail:One.Id.clone(),

				By:String::from("Rail::Reduce"),

				Event:String::from(if Previous.is_none() {
					"Born"
				} else {
					"Changed"
				}),

				State:One.State.clone(),

				Seq,
			});
		}

		Rails.push(One);
	}

	Ok((Rails, Touches))
}

/// Replace the rail table with the rows.
pub fn Write(Store:&Path, Rows:&[Type]) -> Result<usize, String> {
	let Inner = crate::Open::Write(Store)?;

	let Write = Inner.begin_write().map_err(|Each| format!("{Each}"))?;

	{
		let mut At =
			Write.open_table(Table::Rail).map_err(|Each| format!("{Each}"))?;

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
			if Each.Id.is_empty() {
				return Err(String::from("a rail needs an id"));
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
			Table::Metadata_For("rails").as_str(),
			MetadataBytes.as_slice(),
		)
		.map_err(|Each| format!("{Each}"))?;
	}

	Write.commit().map_err(|Each| format!("{Each}"))?;

	Ok(Rows.len())
}

/// Every rail the store holds, sorted by id.
pub fn Read(Store:&Path) -> Result<Vec<Type>, String> {
	let Inner = crate::Open::Read(Store)?;

	let Read = Inner.begin_read().map_err(|Each| format!("{Each}"))?;

	let mut Out:Vec<Type> = Vec::new();

	if let Ok(At) = Read.open_table(Table::Rail) {
		for Each in At.iter().map_err(|Problem| format!("{Problem}"))? {
			let (Key, Bytes) = Each.map_err(|Problem| format!("{Problem}"))?;

			let One:Type =
				serde_json::from_slice(Bytes.value()).map_err(|Problem| {
					format!("rail `{}`: {Problem}", Key.value())
				})?;

			Out.push(One);
		}
	}

	Out.sort_by(|A, B| A.Key().cmp(&B.Key()));

	Ok(Out)
}

/// Append (upsert) touches to the journal.
pub fn Write_Touches(Store:&Path, Rows:&[Touch]) -> Result<usize, String> {
	let Inner = crate::Open::Write(Store)?;

	let Write = Inner.begin_write().map_err(|Each| format!("{Each}"))?;

	{
		let mut At =
			Write.open_table(Table::Touch).map_err(|Each| format!("{Each}"))?;

		for Each in Rows {
			let Bytes =
				serde_json::to_vec(Each).map_err(|Each| format!("{Each}"))?;

			At.insert(Each.Key().as_str(), Bytes.as_slice())
				.map_err(|Each| format!("{Each}"))?;
		}
	}

	Write.commit().map_err(|Each| format!("{Each}"))?;

	Ok(Rows.len())
}

/// Every touch the store holds, sorted by rail then sequence.
pub fn Read_Touches(Store:&Path) -> Result<Vec<Touch>, String> {
	let Inner = crate::Open::Read(Store)?;

	let Read = Inner.begin_read().map_err(|Each| format!("{Each}"))?;

	let mut Out:Vec<Touch> = Vec::new();

	if let Ok(At) = Read.open_table(Table::Touch) {
		for Each in At.iter().map_err(|Problem| format!("{Problem}"))? {
			let (Key, Bytes) = Each.map_err(|Problem| format!("{Problem}"))?;

			let One:Touch =
				serde_json::from_slice(Bytes.value()).map_err(|Problem| {
					format!("touch `{}`: {Problem}", Key.value())
				})?;

			Out.push(One);
		}
	}

	Out.sort_by(|A, B| (A.Rail.clone(), A.Seq).cmp(&(B.Rail.clone(), B.Seq)));

	Ok(Out)
}
