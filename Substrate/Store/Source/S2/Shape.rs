//! # LibraryStore::S2::Shape: a lexeme shape stored as an S2 path and cover
//!
//! ## Contract
//!
//! - `S2Shape` rows `{ ID, Name, Kind, Region, Path, Arity, Emit_Digest,
//!   Status, Digest }` MUST record one shape; `Kind` is `Atom`, `Shape`,
//!   `Sequence` or `Flow`; `Region`/`Path` are 16-hex cell keys.
//! - A shape without id, name or kind MUST be refused; digest MUST match the
//!   row.
//!
//! ## Limits
//!
//! - Shapes have hierarchical keys; invocations, sequences and flows reference
//!   the same cells.
//! - No macro-time token template without a durable address;
//!   kind/region/path/digest outside the contract are refused.

Family! {

	S2Shape,

	Schema: "Land.Knowledge.S2Shape/dev",

	Table: S2Shape,

	Title: "S2Shapes",

	Projection: "s2_shapes",

	Key_Mode: Summary,

	Field {
		/// Stable shape id (`S2Shape/Texted`).
		ID: String,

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

	Key: |Each: &Type| Each.ID.clone(),

	Defaults: Defaults_Decl(),

	Validate: |_Store: &std::path::Path, Each: &Type| {
		Operational::Seal::Require(
			"an S2 shape",

			&[("Id", &Each.ID), ("Name", &Each.Name), ("Kind", &Each.Kind)],
		)?;

		Operational::Seal::One_Of(
			"S2 shape",

			&Each.ID,

			"kind",

			&Each.Kind,

			&["Atom", "Shape", "Sequence", "Flow"],
		)?;

		Operational::Seal::One_Of(
			"S2 shape",

			&Each.ID,

			"status",

			&Each.Status,

			&["Draft", "Active", "Retired"],
		)?;

		Spatial::Cell::Validate_Region(&Each.Region)?;

		Spatial::Cell::Validate_Path(&Each.Path)?;

		Operational::Seal::Sealed(
			"S2 shape",

			&Each.ID,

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

	Operational::Seal::Digest(&[
		&Each.ID,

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
		Arity:3,

		Digest:String::new(),

		Emit_Digest:String::from("pending"),

		ID:String::from("S2Shape/Texted"),

		Kind:String::from("Shape"),

		Name:String::from("Texted"),

		Path:Root.clone(),

		Region:Root.clone(),

		Status:String::from("Draft"),
	};

	Row.Digest = Digest_For(&Row);

	vec![Row]
}

/// The face-0 root cell key (level 0).
fn S2Root() -> String { Spatial::Cell::Key(1u64 << 60) }
