//! # LibraryStore::S2::Link: an edge between a file/artifact cell and a shape/flow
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

	Table: S2Link,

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

	Defaults: Defaults_Decl(),

	Validate: |_Store: &std::path::Path, Each: &Type| {
		Operational::Seal::Require(
			"an S2 link",

			&[("From", &Each.From), ("To", &Each.To), ("Kind", &Each.Kind)],
		)?;

		Operational::Seal::One_Of(
			"S2 link",

			&Each.From,

			"kind",

			&Each.Kind,

			&["File", "Artifact", "Assembly", "Placement", "Invocation"],
		)?;

		Operational::Seal::Sealed(
			"S2 link",

			&Each.From,

			&Each.Digest,

			&Digest_For(Each),
		)?;

		Ok(())
	},

	Message: "every S2 link names its source, target, kind and digest",
}

/// SHA-256 over the link's endpoints and kind.
pub fn Digest_For(Each:&Type) -> String {

	Operational::Seal::Digest(&[&Each.From, &Each.To, &Each.Kind])
}

/// The stored seed link: the boot program file to its control-flow template.
fn Defaults_Decl() -> Vec<Type> {

	let mut Row = Type {
		Digest:String::new(),

		From:String::from(
			"Element/Rest/Configuration/Source/Rewrite/Programs/Boot/Main.ts",
		),

		Kind:String::from("File"),

		To:String::from("ControlFlow/Boot.Advance"),
	};

	Row.Digest = Digest_For(&Row);

	vec![Row]
}
