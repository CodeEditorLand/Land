//! # Store::S2Sequence: an ordered invocation sequence stored as an S2 path
//!
//! ## Contract
//!
//! - `S2Sequence` rows `{ Id, Path, Steps, Region, Digest }` MUST record one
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

	Table: S2Sequence,

	Title: "S2Sequences",

	Projection: "s2_sequences",

	Key_Mode: Summary,

	Field {
		/// Stable sequence id (`S2Sequence/Boot.Advance`).
		Id: String,

		/// The ordered path: `>`-joined 16-hex cell keys.
		Path: String,

		/// The `S2Invocation` ids in order.
		Steps: Vec<String>,

		/// The cover: comma-joined 16-hex cell keys.
		Region: String,

		/// SHA-256 over the sequence's identity, path, steps and region.
		Digest: String,
	},

	Key: |Each: &Type| Each.Id.clone(),

	Defaults: Defaults_Decl(),

	Validate: |_Store: &std::path::Path, Each: &Type| {
		crate::Seal::Require(
			"an S2 sequence",

			&[("Id", &Each.Id), ("Path", &Each.Path)],
		)?;

		for Cell in Each.Path.split('>').filter(|Each| !Each.is_empty()) {
			crate::S2Cell::Parse_Key(Cell)?;
		}

		for Cell in Each.Region.split(',').filter(|Each| !Each.is_empty()) {
			crate::S2Cell::Parse_Key(Cell)?;
		}

		crate::Seal::Sealed(
			"S2 sequence",

			&Each.Id,

			&Each.Digest,

			&Digest_For(Each),
		)?;

		Ok(())
	},

	Message: "every S2 sequence names its id, path, steps, region and digest",
}

/// SHA-256 over the sequence's identity, path, steps and region.
pub fn Digest_For(Each:&Type) -> String {
	crate::Seal::Digest(&[
		&Each.Id,
		&Each.Path,
		&Each.Steps.join(";"),
		&Each.Region,
	])
}

/// The stored seed sequence: the boot `Advance` invocation under the face-0
/// root.
fn Defaults_Decl() -> Vec<Type> {
	let Root = crate::S2Cell::Key(1u64 << 60);

	let mut Row = Type {
		Digest:String::new(),

		Id:String::from("S2Sequence/Boot.Advance"),

		Path:Root.clone(),

		Region:Root,

		Steps:vec![String::from("Boot.Advance.Invoke")],
	};

	Row.Digest = Digest_For(&Row);

	vec![Row]
}
