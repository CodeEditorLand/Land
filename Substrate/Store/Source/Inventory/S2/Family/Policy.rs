//! # LibraryStore::Inventory::S2::Family::Policy: a rail as an S2 cell with an on/off state
//!
//! ## Contract
//!
//! - `S2Policy` rows `{ Rail, Cell, State, Digest }` MUST address one rail by a
//!   16-hex S2 cell and set `State` to `On` or `Off`; rows are self-sealing.
//! - A policy without rail, cell or state, a non-16-hex cell, a state outside
//!   `On`/`Off`, or a mismatched digest MUST be refused.
//!
//! ## Limits
//!
//! - Cells let a subtree of rails be selected, diffed and reflowed together.
//! - Control-flow templates reference rail ids; the cell groups them.

Family! {

	S2Policy,

	Schema: "Land.Knowledge.S2Policy/dev",

	Table: Tabular::Storage::Table::S2::Cell::S2Policy::Const,

	Title: "S2Policies",

	Projection: "s2_policies",

	Key_Mode: Summary,

	Field {
		/// The rail id (`Rail/Capability.TauriIPC`).
		Rail: String,

		/// The S2 cell key (16 lowercase hex digits).
		Cell: String,

		/// `On` | `Off`.
		State: String,

		/// SHA-256 over `Rail|Cell|State`.
		Digest: String,
	},

	Key: |Each: &Type| Each.Rail.clone(),

	Defaults: Defaults_Decl::Fn(),

	Validate: |_Store: &std::path::Path, Each: &Type| {
		Operational::Seal::Require::Fn(
			"an S2 policy",

			&[("Rail", &Each.Rail), ("Cell", &Each.Cell), ("State", &Each.State)],
		)?;

		Spatial::Cell::Address::Parse_Key::Fn(&Each.Cell)?;

		Operational::Seal::One_Of::Fn(
			"S2 policy",

			&Each.Rail,

			"state",

			&Each.State,

			&["On", "Off"],
		)?;

		Operational::Seal::Sealed::Fn(
			"S2 policy",

			&Each.Rail,

			&Each.Digest,

			&Digest_For::Fn(Each),
		)?;

		Ok(())
	},

	Message: "every S2 policy names its rail, cell, state and digest",
}

#[path = "Policy/ImplKeyed_Row.rs"]
pub mod ImplKeyed_Row;

#[path = "Policy/Digest_For.rs"]
pub mod Digest_For;

#[path = "Policy/State_Of.rs"]
pub mod State_Of;

#[path = "Policy/Defaults_Decl.rs"]
pub mod Defaults_Decl;

