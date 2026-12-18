//! # Store::S2Link: an edge between a file/artifact cell and a shape/flow
//!
//! ## What this is
//!
//! `S2Link` rows: `{ From, To, Kind, Digest }` - one link from a source cell
//! (a file, an artifact, an assembly, a placement) to a target cell (a
//! shape, a template, a flow, an invocation). `Kind` is `File`, `Artifact`,
//! `Assembly`, `Placement` or `Invocation`. The row is self-sealing.
//!
//! ## Why it exists
//!
//! The links to files and assembly were path strings in several Elements. As
//! rows keyed by `From/To/Kind`, a move or a reflow updates one edge and every
//! consumer sees the new relation; a dangling link is a named gate failure.
//!
//! ## What it refuses
//!
//! - A link without a source, target or kind.
//! - A kind outside `File`, `Artifact`, `Assembly`, `Placement`, `Invocation`.
//! - A digest that does not match the row.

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
		crate::Seal::Require(
			"an S2 link",

			&[("From", &Each.From), ("To", &Each.To), ("Kind", &Each.Kind)],
		)?;

		crate::Seal::One_Of(
			"S2 link",

			&Each.From,

			"kind",

			&Each.Kind,

			&["File", "Artifact", "Assembly", "Placement", "Invocation"],
		)?;

		crate::Seal::Sealed(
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
	crate::Seal::Digest(&[&Each.From, &Each.To, &Each.Kind])
}

/// The stored seed link: the boot program file to its control-flow template.
fn Defaults_Decl() -> Vec<Type> {
	let mut Row = Type {
		From:String::from(
			"Element/Rest/Configuration/Source/Rewrite/Programs/Boot/Main.ts",
		),

		To:String::from("ControlFlow/Boot.Advance"),

		Kind:String::from("File"),

		Digest:String::new(),
	};

	Row.Digest = Digest_For(&Row);

	vec![Row]
}
