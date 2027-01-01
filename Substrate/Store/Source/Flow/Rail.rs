//! # LibraryStore::Flow::Rail: rail states and their reducer journal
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

Family! {

	Rail,

	Schema: "Land.Knowledge.Rail/dev",

	Table: Tabular::Storage::Table::Structure::Flow::Rail::Const,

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
	pub Rail: String,

	/// The reducer that touched the rail.
	pub By: String,

	pub Event: String,

	pub State: String,

	pub Seq: u64,
}

#[path = "Rail/Key.rs"]
pub mod Key;

#[path = "Rail/Rail_Of.rs"]
pub mod Rail_Of;

#[path = "Rail/Reduce.rs"]
pub mod Reduce;

#[path = "Rail/Write_Touches.rs"]
pub mod Write_Touches;

#[path = "Rail/Read_Touches.rs"]
pub mod Read_Touches;

use std::path::Path;

use redb::ReadableDatabase;
use serde::{Deserialize, Serialize};
use bbtree::unsync::BBTreeMap;
use Tabular::Storage::Table;
