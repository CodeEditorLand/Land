//! # LibraryStore::S2::Invocation: one shape invocation as a stored edge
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

	Table: S2Invocation,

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

	Defaults: Defaults_Decl(),

	Validate: |_Store: &std::path::Path, Each: &Type| {
		Operational::Seal::Require(
			"an S2 invocation",

			&[("Id", &Each.ID), ("Shape", &Each.Shape), ("Site", &Each.Site)],
		)?;

		Operational::Seal::Sealed(
			"S2 invocation",

			&Each.ID,

			&Each.Digest,

			&Digest_For(Each),
		)?;

		Ok(())
	},

	Message: "every S2 invocation names its id, shape, site, args, result, sequence, seq and digest",
}

/// SHA-256 over the invocation's identity, shape, site, args, result,
/// sequence and order.
pub fn Digest_For(Each:&Type) -> String {

	Operational::Seal::Digest(&[
		&Each.ID,

		&Each.Shape,

		&Each.Site,

		&Each.Args.join(","),

		&Each.Result,

		&Each.Sequence,

		&Each.Seq.to_string(),
	])
}

/// The stored seed invocation: the boot `Advance` call of the `Texted` shape.
fn Defaults_Decl() -> Vec<Type> {

	let mut Row = Type {
		Args:vec![String::from("Phase")],

		Digest:String::new(),

		ID:String::from("Boot.Advance.Invoke"),

		Result:String::from("pending"),

		Seq:1,

		Sequence:String::from("S2Sequence/Boot.Advance"),

		Shape:String::from("S2Shape/Texted"),

		Site:String::from(
			"Element/Rest/Configuration/Source/Rewrite/Programs/Boot/Main.ts:\
			 36",
		),
	};

	Row.Digest = Digest_For(&Row);

	vec![Row]
}
