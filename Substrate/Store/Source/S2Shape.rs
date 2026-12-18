//! # Store::S2Shape: a lexeme shape stored as an S2 path and cover
//!
//! ## What this is
//!
//! `S2Shape` rows: `{ Id, Name, Kind, Region, Path, Arity, Emit_Digest,
//! Status, Digest }` - one shape of the scripting lexicon: `Kind` is `Atom`,
//! `Shape`, `Sequence` or `Flow`; `Region` is the cover (comma-joined 16-hex
//! cell keys); `Path` is the ordered cell path (`>`-joined 16-hex keys);
//! `Arity` is the parameter count; `Emit_Digest` is the normalized token
//! digest. The row is self-sealing.
//!
//! ## Why it exists
//!
//! A lexeme shape was a macro-time token template with no durable address.
//! As an S2 row the shape has a hierarchical key (a parent cell contains its
//! children, a range scan lists a subtree), a cover for region queries and a
//! path for order; invocations, sequences and flows reference the same cells,
//! so S2 on S2 can compose them.
//!
//! ## What it refuses
//!
//! - A shape without an id, name or kind.
//! - A kind outside `Atom`, `Shape`, `Sequence`, `Flow`.
//! - A region or path cell that is not a 16-hex S2 key.
//! - A digest that does not match the row.

Family! {

	S2Shape,

	Schema: "Land.Knowledge.S2Shape/dev",

	Table: S2Shape,

	Title: "S2Shapes",

	Projection: "s2_shapes",

	Key_Mode: Summary,

	Field {
		/// Stable shape id (`S2Shape/Texted`).
		Id: String,

		/// The lexeme name (`Texted`, `Digest`, ...).
		Name: String,

		/// `Atom` | `Shape` | `Sequence` | `Flow`.
		Kind: String,

		/// The cover: comma-joined 16-hex cell keys.
		Region: String,

		/// The ordered path: `>`-joined 16-hex cell keys.
		Path: String,

		/// The parameter count.
		Arity: u16,

		/// The normalized token digest of the emitted expression.
		Emit_Digest: String,

		/// `Draft` | `Active` | `Retired`.
		Status: String,

		/// SHA-256 over the shape's identity, kind, region, path and arity.
		Digest: String,
	},

	Key: |Each: &Type| Each.Id.clone(),

	Defaults: Defaults_Decl(),

	Validate: |_Store: &std::path::Path, Each: &Type| {
		crate::Seal::Require(
			"an S2 shape",

			&[("Id", &Each.Id), ("Name", &Each.Name), ("Kind", &Each.Kind)],
		)?;

		crate::Seal::One_Of(
			"S2 shape",

			&Each.Id,

			"kind",

			&Each.Kind,

			&["Atom", "Shape", "Sequence", "Flow"],
		)?;

		crate::Seal::One_Of(
			"S2 shape",

			&Each.Id,

			"status",

			&Each.Status,

			&["Draft", "Active", "Retired"],
		)?;

		for Cell in Each.Region.split(',').filter(|Each| !Each.is_empty()) {
			crate::S2Cell::Parse_Key(Cell)?;
		}

		for Cell in Each.Path.split('>').filter(|Each| !Each.is_empty()) {
			crate::S2Cell::Parse_Key(Cell)?;
		}

		crate::Seal::Sealed(
			"S2 shape",

			&Each.Id,

			&Each.Digest,

			&Digest_For(Each),
		)?;

		Ok(())
	},

	Message: "every S2 shape names its id, name, kind, region, path, arity, emit digest, status and digest",
}

/// SHA-256 over the shape's identity, kind, region, path, arity, emit digest
/// and status.
pub fn Digest_For(Each:&Type) -> String {
	crate::Seal::Digest(&[
		&Each.Id,
		&Each.Name,
		&Each.Kind,
		&Each.Region,
		&Each.Path,
		&Each.Arity.to_string(),
		&Each.Emit_Digest,
		&Each.Status,
	])
}

/// The stored seed shape: the `Texted` lexeme, at the face-0 root cell.
fn Defaults_Decl() -> Vec<Type> {
	let Root = S2Root();

	let mut Row = Type {
		Id:String::from("S2Shape/Texted"),

		Name:String::from("Texted"),

		Kind:String::from("Shape"),

		Region:Root.clone(),

		Path:Root,

		Arity:3,

		Emit_Digest:String::from("pending"),

		Status:String::from("Draft"),

		Digest:String::new(),
	};

	Row.Digest = Digest_For(&Row);

	vec![Row]
}

/// The face-0 root cell key (level 0).
fn S2Root() -> String { crate::S2Cell::Key(1u64 << 60) }
