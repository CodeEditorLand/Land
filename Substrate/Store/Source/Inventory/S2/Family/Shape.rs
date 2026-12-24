//! # LibraryStore::Inventory::S2::Family::Shape: a lexeme shape stored as an S2 path and cover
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

	Table: Tabular::Storage::Table::S2::Cell::S2Shape::Const,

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

	Defaults: Defaults_Decl::Fn(),

	Validate: |_Store: &std::path::Path, Each: &Type| {
		Operational::Seal::Require::Fn(
			"an S2 shape",

			&[("Id", &Each.ID), ("Name", &Each.Name), ("Kind", &Each.Kind)],
		)?;

		Operational::Seal::One_Of::Fn(
			"S2 shape",

			&Each.ID,

			"kind",

			&Each.Kind,

			&["Atom", "Shape", "Sequence", "Flow"],
		)?;

		Operational::Seal::One_Of::Fn(
			"S2 shape",

			&Each.ID,

			"status",

			&Each.Status,

			&["Draft", "Active", "Retired"],
		)?;

		Spatial::Cell::Region::Validate_Region::Fn(&Each.Region)?;

		Spatial::Cell::Region::Validate_Path::Fn(&Each.Path)?;

		Operational::Seal::Sealed::Fn(
			"S2 shape",

			&Each.ID,

			&Each.Digest,

			&Digest_For::Fn(Each),
		)?;

		Ok(())
	},

	Message: "every S2 shape names its id, name, kind, region, path, arity, emit digest, status and digest",
}

#[path = "Shape/Digest_For.rs"]
pub mod Digest_For;

#[path = "Shape/Defaults_Decl.rs"]
pub mod Defaults_Decl;

#[path = "Shape/S2Root.rs"]
pub mod S2Root;

