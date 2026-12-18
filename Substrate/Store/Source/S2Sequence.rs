//! # Store::S2Sequence: an ordered invocation sequence stored as an S2 path
//!
//! ## What this is
//!
//! `S2Sequence` rows: `{ Id, Path, Steps, Region, Digest }` - one sequence of
//! invocations: `Path` is the ordered cell path (`>`-joined 16-hex keys),
//! `Steps` are the `S2Invocation` ids in order, `Region` is the cover
//! (comma-joined keys). The row is self-sealing.
//!
//! ## Why it exists
//!
//! A call chain is itself a shape: the sequence has an S2 path (order) and a
//! cover (membership), so a sequence can be referenced by a flow and reflowed
//! when one of its invocation cells moves.
//!
//! ## What it refuses
//!
//! - A sequence without an id or path.
//! - A path or region cell that is not a 16-hex S2 key.
//! - A digest that does not match the row.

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
		Id:String::from("S2Sequence/Boot.Advance"),

		Path:Root.clone(),

		Steps:vec![String::from("Boot.Advance.Invoke")],

		Region:Root,

		Digest:String::new(),
	};

	Row.Digest = Digest_For(&Row);

	vec![Row]
}
