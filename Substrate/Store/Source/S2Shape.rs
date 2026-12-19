//! # Store::S2Shape: a lexeme shape stored as an S2 path and cover
//!
//! ## Contract
//!
//! - `S2Shape` rows `{ Id, Name, Kind, Region, Path, Arity, Emit_Digest,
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
		Arity:3,

		Digest:String::new(),

		Emit_Digest:String::from("pending"),

		Id:String::from("S2Shape/Texted"),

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
fn S2Root() -> String { crate::S2Cell::Key(1u64 << 60) }
