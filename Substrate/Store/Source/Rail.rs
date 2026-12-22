//! # LibraryStore::Rail: rail states and their reducer journal
//!
//! ## Contract
//!
//! - `Rail` rows `{ ID, State: On|Off, Seq, Digest }` MUST exist for every
//!   capability (`Capability/<ID>`) and route (`Route/<Command>`); `Touch` rows
//!   `{ Rail, By, Event, State, Seq }` MUST be append-only and idempotent.
//! - `Rail::Reduce` MUST derive rail states from `Capability`, `Composition`,
//!   `Route` and `Selection`; a missing composition MUST be an error, never a
//!   silent Off; a rail without id MUST be refused at write.
//!
//! ## Limits
//!
//! - cfg is a stop on a rail; subscribers read rails.
//! - `Unknown` is never produced by the reducer.

use std::path::Path;

use redb::ReadableDatabase;

use serde::{Deserialize, Serialize};

use bbtree::unsync::BBTreeMap;

use Tabular::Table;

Family! {

	Rail,

	Schema: "Land.Knowledge.Rail/dev",

	Table: Rail,

	Title: "Rails",

	Projection: "rails",

	Field {
		ID: String,

		/// `On` | `Off`.
		State: String,

		Seq: u64,

		Digest: String,
	},

	Key: |Each: &Type| Each.ID.clone(),

	Defaults: Vec::new(),

	Validate: |_Store: &std::path::Path, Each: &Type| {
		if Each.ID.is_empty() {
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

fn Rail_Of(ID:&str, State:&str, Seq:u64) -> Type {

	let Digest = Operational::Seal::Digest(&[ID, State]);

	Type { Digest, ID:ID.to_string(), Seq, State:State.to_string() }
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
		.find(|Each| Each.ID == Active)
		.ok_or_else(|| format!("composition `{Active}` is absent"))?;

	let mut Desired:Vec<Type> = Vec::new();

	for Capability in Capabilities {
		let Present =
			crate::Composition::Provides_Capability(Composition, Capability);

		Desired.push(Rail_Of(
			&format!("Capability/{}", Capability.ID),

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
		Existing.iter().map(|Each| (Each.ID.as_str(), Each)).collect();

	for mut One in Desired {
		let Previous = Existing_By_ID.get(One.ID.as_str());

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

		One.Digest = Operational::Seal::Digest(&[&One.ID, &One.State]);

		if Changed {
			Touches.push(Touch {
				By:String::from("Rail::Reduce"),

				Event:String::from(if Previous.is_none() {
					"Born"
				} else {
					"Changed"
				}),

				Rail:One.ID.clone(),

				Seq,

				State:One.State.clone(),
			});
		}

		Rails.push(One);
	}

	Ok((Rails, Touches))
}

/// Append (upsert) touches to the journal.
///
/// Inside an active transaction (the cascade runs reducers in one) the touches
/// join that transaction instead of opening the store a second time.
pub fn Write_Touches(Store:&Path, Row:&[Touch]) -> Result<usize, String> {

	let Encoded:Vec<(String, Vec<u8>)> = Row
		.iter()
		.map(|Each| {
			let Bytes = S!(Try(serde_json::to_vec(Each)))?;

			Ok((Each.Key(), Bytes))
		})
		.collect::<Result<Vec<_>, String>>()?;

	crate::Family::Write_Encoded(Store, Table::Touch, &Encoded)
}

/// Every touch the store holds, sorted by rail then sequence.
pub fn Read_Touches(Store:&Path) -> Result<Vec<Touch>, String> {

	let Inner = Tabular::Open::Read(Store)?;

	let Read = S!(Try(Inner.begin_read()))?;

	let Row = Tabular::Row::Bytes(&Read, Table::Touch)?;

	let mut Out:Vec<Touch> = Tabular::Row::Parse(Row, |Key, Bytes| {
		S!(Spanned(serde_json::from_slice(Bytes), "touch `{}`: {}", Key))
	})?;

	crate::Family::Sort_By(&mut Out, |Each| (Each.Rail.clone(), Each.Seq));

	Ok(Out)
}
