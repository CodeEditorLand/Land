//! # LibraryStore::Inventory::S2::Family::Link: an edge between a file/artifact cell and a shape/flow
//!
//! ## Contract
//!
//! - `S2Link` rows `{ From, To, Kind, Digest }` MUST record one edge from a
//!   source cell to a target cell; `Kind` is `File`, `Artifact`, `Assembly`,
//!   `Placement` or `Invocation`; rows are self-sealing.
//! - A link without source, target or kind, a kind outside the five, or a
//!   mismatched digest MUST be refused.
//!
//! ## Limits
//!
//! - Rows are keyed by `From/To/Kind`; a move or reflow updates one edge and
//!   every consumer sees it.
//! - A dangling link is a named gate failure.

Family! {

	S2Link,

	Schema: "Land.Knowledge.S2Link/dev",

	Table: Tabular::Storage::Table::S2::Cell::S2Link::Const,

	Title: "S2Links",

	Projection: "s2_links",

	Key_Mode: Summary,

	Field {
		/// The source address or cell id.
		From: String,

		/// The target id or cell.
		To: String,

		/// `File` | `Artifact` | `Assembly` | `Placement` | `Invocation`.
		Kind: String,

		/// SHA-256 over `From|To|Kind`.
		Digest: String,
	},

	Key: |Each: &Type| format!("{}/{}/{}", Each.From, Each.To, Each.Kind),

	Defaults: Defaults_Decl::Fn(),

	Validate: |_Store: &std::path::Path, Each: &Type| {
		Operational::Seal::Require::Fn(
			"an S2 link",

			&[("From", &Each.From), ("To", &Each.To), ("Kind", &Each.Kind)],
		)?;

		Operational::Seal::One_Of::Fn(
			"S2 link",

			&Each.From,

			"kind",

			&Each.Kind,

			&["File", "Artifact", "Assembly", "Placement", "Invocation"],
		)?;

		Operational::Seal::Sealed::Fn(
			"S2 link",

			&Each.From,

			&Each.Digest,

			&Digest_For::Fn(Each),
		)?;

		Ok(())
	},

	Message: "every S2 link names its source, target, kind and digest",
}

#[path = "Link/Digest_For.rs"]
pub mod Digest_For;

#[path = "Link/Defaults_Decl.rs"]
pub mod Defaults_Decl;

