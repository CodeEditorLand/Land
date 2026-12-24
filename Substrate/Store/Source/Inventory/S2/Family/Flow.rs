//! # LibraryStore::Inventory::S2::Family::Flow: a flow stored as a cover of sequences
//!
//! ## Contract
//!
//! - `S2Flow` rows `{ ID, Element, Path, Steps, Inputs, Outputs, Reducer,
//!   Checks, Parent, Region, Digest }` MUST record one flow; path and region
//!   cells are 16-hex S2 keys; rows are self-sealing.
//! - A flow without id or element, a non-16-hex path/region cell, or a
//!   mismatched digest MUST be refused.
//!
//! ## Limits
//!
//! - `S2::Address::Reflow` recomputes the cover when any step cell changes; parent flows
//!   reference child flows by cell.
//! - No flow outside the S2 plan.

Family! {

	S2Flow,

	Schema: "Land.Knowledge.S2Flow/dev",

	Table: Tabular::Storage::Table::S2::Cell::S2Flow::Const,

	Title: "S2Flows",

	Projection: "s2_flows",

	Key_Mode: Summary,

	Field {
		/// Stable flow id (`S2Flow/Boot.Advance`).
		ID: String,

		/// The Element that owns the flow.
		Element: String,

		/// The ordered path: `>`-joined 16-hex cell keys.
		Path: String,

		/// The `S2Sequence` ids in order.
		Steps: Vec<String>,

		/// The flow's inputs.
		Inputs: Vec<String>,

		/// The flow's outputs.
		Outputs: Vec<String>,

		/// The reducer that projects the flow.
		Reducer: String,

		/// The checks that must pass for the flow.
		Checks: Vec<String>,

		/// The parent flow id, empty for a root flow.
		Parent: String,

		/// The cover: comma-joined 16-hex cell keys.
		Region: String,

		/// SHA-256 over the flow's identity, element, path, steps and cover.
		Digest: String,
	},

	Key: |Each: &Type| Each.ID.clone(),

	Defaults: Defaults_Decl::Fn(),

	Validate: |_Store: &std::path::Path, Each: &Type| {
		Operational::Seal::Require::Fn(
			"an S2 flow",

			&[("Id", &Each.ID), ("Element", &Each.Element)],
		)?;

		Spatial::Cell::Region::Validate_Path::Fn(&Each.Path)?;

		Spatial::Cell::Region::Validate_Region::Fn(&Each.Region)?;

		Operational::Seal::Sealed::Fn(
			"S2 flow",

			&Each.ID,

			&Each.Digest,

			&Digest_For::Fn(Each),
		)?;

		Ok(())
	},

	Message: "every S2 flow names its id, element, path, steps, inputs, outputs, reducer, checks, parent, region and digest",
}

#[path = "Flow/Digest_For.rs"]
pub mod Digest_For;

#[path = "Flow/Defaults_Decl.rs"]
pub mod Defaults_Decl;

