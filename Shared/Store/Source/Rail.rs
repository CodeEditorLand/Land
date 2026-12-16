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

use redb::ReadableDatabase;
use serde::{Deserialize, Serialize};
use bbtree::unsync::BBTreeMap;

use crate::Table;

crate::Family! {

	Rail,

	Schema: "Land.Knowledge.Rail/dev",

	Table: Rail,

	Title: "Rails",

	Projection: "rails",

	Fields {
		Id: String,

		/// `On` | `Off`.
		State: String,

		Seq: u64,

		Digest: String,
	},

	Key: |Each: &Type| Each.Id.clone(),

	Defaults: Vec::new(),

	Validate: |_Store: &std::path::Path, Each: &Type| {
		if Each.Id.is_empty() {
			return Err(String::from("a rail needs an id"));
		}

		Ok(())
	},

	Message: "every rail names its id, state, sequence and digest",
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
		let Present =
			crate::Composition::Provides_Capability(Composition, Capability);

		Desired.push(Rail_Of(
			&format!("Capability/{}", Capability.Id),
			if Present { "On" } else { "Off" },
			0,
		));
	}

	for Route in Routes {
		let Present = crate::Composition::Provides_With(
			Capabilities,
			Composition,
			&Route.Capability,
		) && Route.State != "Refused";

		Desired.push(Rail_Of(
			&format!("Route/{}", Route.Command),
			if Present { "On" } else { "Off" },
			0,
		));
	}

	let mut Rails:Vec<Type> = Vec::new();

	let mut Touches:Vec<Touch> = Vec::new();

	// The rails already in the store, by id: the loop below asks for the same
	// id once per desired rail, so an indexed lookup replaces a scan of the
	// whole table for each one.
	let Existing_By_ID:BBTreeMap<&str, &Type> =
		Existing.iter().map(|Each| (Each.Id.as_str(), Each)).collect();

	for mut One in Desired {
		let Previous = Existing_By_ID.get(One.Id.as_str());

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

	let Rows = crate::Rows::Bytes(&Read, Table::Touch)?;

	let mut Out:Vec<Touch> = crate::Rows::Parse(Rows, |Key, Bytes| {
		serde_json::from_slice(Bytes)
			.map_err(|Problem| format!("touch `{}`: {Problem}", Key))
	})?;

	Out.sort_by(|A, B| (A.Rail.clone(), A.Seq).cmp(&(B.Rail.clone(), B.Seq)));

	Ok(Out)
}
