//! # LibraryStore::Inventory::S2::Family::Sequence: an ordered invocation sequence stored as an S2 path
//!
//! ## Contract
//!
//! - `S2Sequence` rows `{ ID, Path, Steps, Region, Digest }` MUST record one
//!   sequence; `Path` is ordered 16-hex cell keys, `Steps` are `S2Invocation`
//!   ids in order, `Region` is the cover; rows are self-sealing.
//! - A sequence without id or path, a non-16-hex path/region cell, or a
//!   mismatched digest MUST be refused.
//!
//! ## Limits
//!
//! - A sequence is a shape with a path (order) and cover (membership); a flow
//!   references it and reflows when an invocation cell moves.
//! - No sequence outside the S2 plan.

Family! {

	S2Sequence,

	Schema: "Land.Knowledge.S2Sequence/dev",

	Table: Tabular::Storage::Table::S2::Cell::S2Sequence::Const,

	Title: "S2Sequences",

	Projection: "s2_sequences",

	Key_Mode: Summary,

	Field {
		/// Stable sequence id (`S2Sequence/Boot.Advance`).
		ID: String,

		/// The ordered path: `>`-joined 16-hex cell keys.
		Path: String,

		/// The `S2Invocation` ids in order.
		Steps: Vec<String>,

		/// The cover: comma-joined 16-hex cell keys.
		Region: String,

		/// SHA-256 over the sequence's identity, path, steps and region.
		Digest: String,
	},

	Key: |Each: &Type| Each.ID.clone(),

	Defaults: Defaults_Decl::Fn(),

	Validate: |_Store: &std::path::Path, Each: &Type| {
		Operational::Seal::Require::Fn(
			"an S2 sequence",

			&[("Id", &Each.ID), ("Path", &Each.Path)],
		)?;

		Spatial::Cell::Region::Validate_Path::Fn(&Each.Path)?;

		Spatial::Cell::Region::Validate_Region::Fn(&Each.Region)?;

		Operational::Seal::Sealed::Fn(
			"S2 sequence",

			&Each.ID,

			&Each.Digest,

			&Digest_For::Fn(Each),
		)?;

		Ok(())
	},

	Message: "every S2 sequence names its id, path, steps, region and digest",
}

#[path = "Sequence/Digest_For.rs"]
pub mod Digest_For;

#[path = "Sequence/Defaults_Decl.rs"]
pub mod Defaults_Decl;

