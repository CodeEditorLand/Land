//! # LibraryStore::Inventory::S2::Family::Invocation: one shape invocation as a stored edge
//!
//! ## Contract
//!
//! - `S2Invocation` rows `{ ID, Shape, Site, Args, Result, Sequence, Seq,
//!   Digest }` MUST record one call: shape, site cell, args, result digest,
//!   sequence and order; rows are self-sealing.
//! - An invocation without id, shape or site MUST be refused; digest MUST match
//!   the row.
//!
//! ## Limits
//!
//! - Every invocation is an edge `shape -> site` inside a sequence; flows and
//!   sequences reference the same ids.
//! - No prose census of chains.

Family! {

	S2Invocation,

	Schema: "Land.Knowledge.S2Invocation/dev",

	Table: Tabular::Storage::Table::S2::Cell::S2Invocation::Const,

	Title: "S2Invocations",

	Projection: "s2_invocations",

	Key_Mode: Summary,

	Field {
		/// Stable invocation id (`Boot.Advance.Invoke`).
		ID: String,

		/// The `S2Shape` id invoked.
		Shape: String,

		/// The authored site (`path:line`) of the call.
		Site: String,

		/// The argument expressions or cells.
		Args: Vec<String>,

		/// The result digest (empty until emitted).
		Result: String,

		/// The enclosing `S2Sequence` id.
		Sequence: String,

		/// The invocation order inside the sequence.
		Seq: u64,

		/// SHA-256 over the invocation's identity, shape, site, args and order.
		Digest: String,
	},

	Key: |Each: &Type| Each.ID.clone(),

	Defaults: Defaults_Decl::Fn(),

	Validate: |_Store: &std::path::Path, Each: &Type| {
		Operational::Seal::Require::Fn(
			"an S2 invocation",

			&[("Id", &Each.ID), ("Shape", &Each.Shape), ("Site", &Each.Site)],
		)?;

		Operational::Seal::Sealed::Fn(
			"S2 invocation",

			&Each.ID,

			&Each.Digest,

			&Digest_For::Fn(Each),
		)?;

		Ok(())
	},

	Message: "every S2 invocation names its id, shape, site, args, result, sequence, seq and digest",
}

#[path = "Invocation/Digest_For.rs"]
pub mod Digest_For;

#[path = "Invocation/Defaults_Decl.rs"]
pub mod Defaults_Decl;

