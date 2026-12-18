//! # Store::S2Invocation: one shape invocation as a stored edge
//!
//! ## What this is
//!
//! `S2Invocation` rows: `{ Id, Shape, Site, Args, Result, Sequence, Seq,
//! Digest }` - one call of a shape: the shape it invokes, the site cell
//! (`module:line`), the argument cells/expressions, the result digest, the
//! enclosing sequence and the invocation order. The row is self-sealing.
//!
//! ## Why it exists
//!
//! The map of invocations was a census of chains in prose. As rows, every
//! invocation is an edge `shape -> site` inside a sequence; the sequence and
//! flow rows reference the same ids, so the chain
//! `shape <- invocation <- stored <- invocation <- sequence` is queryable and
//! reflowable.
//!
//! ## What it refuses
//!
//! - An invocation without an id, shape or site.
//! - A digest that does not match the row.

Family! {

	S2Invocation,

	Schema: "Land.Knowledge.S2Invocation/dev",

	Table: S2Invocation,

	Title: "S2Invocations",

	Projection: "s2_invocations",

	Key_Mode: Summary,

	Field {
		/// Stable invocation id (`Boot.Advance.Invoke`).
		Id: String,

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

	Key: |Each: &Type| Each.Id.clone(),

	Defaults: Defaults_Decl(),

	Validate: |_Store: &std::path::Path, Each: &Type| {
		crate::Seal::Require(
			"an S2 invocation",

			&[("Id", &Each.Id), ("Shape", &Each.Shape), ("Site", &Each.Site)],
		)?;

		crate::Seal::Sealed(
			"S2 invocation",

			&Each.Id,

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
	crate::Seal::Digest(&[
		&Each.Id,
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
		Id:String::from("Boot.Advance.Invoke"),

		Shape:String::from("S2Shape/Texted"),

		Site:String::from(
			"Element/Rest/Configuration/Source/Rewrite/Programs/Boot/Main.ts:\
			 36",
		),

		Args:vec![String::from("Phase")],

		Result:String::from("pending"),

		Sequence:String::from("S2Sequence/Boot.Advance"),

		Seq:1,

		Digest:String::new(),
	};

	Row.Digest = Digest_For(&Row);

	vec![Row]
}
