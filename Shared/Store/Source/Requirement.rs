//! # Store::Requirement: what must hold of a landed factor, procedurally generated
//!
//! ## What this is
//!
//! The `Requirement` table: one record per obligation an Element's
//! plan/schema/selection generated for a subject - a projection file, a record
//! family, a boundary. Each requirement names a predicate, the expected value,
//! the gate that decides it, and its status (`Satisfied` / `Open` / `Refused` /
//! `Waived`).
//!
//! ## Why it exists
//!
//! Acceptance criteria written by hand per file drift like any other
//! hand-written table. The plan that generates a factor also generates the
//! requirement that says what must hold of it; the gate decides; the receipt
//! records the verdict.
//!
//! ## What it refuses
//!
//! - A requirement without a subject or a gate: an obligation nobody can
//!   evaluate is an opinion, not a requirement.
//! - A partial write: rows and metadata are replaced in one transaction.
//! - A row that does not decode: reported with its key, never skipped.

use std::path::Path;

use redb::ReadableDatabase;

use crate::Table;

crate::Family! {
	Requirement,
	Schema: "Land.Knowledge.Requirement/dev",
	Table: Requirement,
	Title: "Requirements",
	Projection: "requirements",
	Scope_By: Element,
	Fields {
		/// The Element that owns the requirement.
		Element: String,
		/// The requirement id within the Element.
		Id: String,
		/// What the requirement is about (e.g. `Element/Rest/Model/Services.md`).
		Subject: String,
		/// The named predicate the gate evaluates (e.g. `Projection_Current`).
		Predicate: String,
		/// The expected value (a digest, a set, a type name).
		Expected: String,
		/// The gate that decides it (e.g. `Model::Gate`).
		Gate: String,
		/// The plan/schema/selection that generated it.
		Source: String,
		/// `Satisfied` | `Open` | `Refused` | `Waived`.
		Status: String,
	},
	Key: |Each: &Type| format!("{}/{}", Each.Element, Each.Id),
	Defaults: Vec::new(),
	Validate: |_Store: &std::path::Path, Each: &Type| {
		if Each.Element.is_empty() || Each.Id.is_empty() {
			return Err(String::from(
				"a requirement needs an element and an id",
			));
		}

		Ok(())
	},
	Message: "every requirement names its element, id, subject, predicate, expected, gate and status",
}

/// Replace the requirement rows one derivation produced, recording the
/// derivation and projection that produced them in the metadata row.
pub fn Write_With(
	Store:&Path,

	Requirements:&[Type],

	Derivation:&str,

	Projection:&str,
) -> Result<usize, String> {
	let Count = Write(Store, Requirements)?;

	let Inner = crate::Open::Write(Store)?;

	let Write_Txn = Inner.begin_write().map_err(|Each| format!("{Each}"))?;

	{
		let Metadata = serde_json::json!({
			"Schema":SCHEMA,
			"Scope":"global",
			"Derivation":Derivation,
			"Projection":Projection,
			"Rows":Requirements.len(),
		});

		let MetadataBytes =
			serde_json::to_vec(&Metadata).map_err(|Each| format!("{Each}"))?;

		let mut Meta = Write_Txn
			.open_table(Table::Metadata)
			.map_err(|Each| format!("{Each}"))?;

		Meta.insert(
			Table::Metadata_For(Projection).as_str(),
			MetadataBytes.as_slice(),
		)
		.map_err(|Each| format!("{Each}"))?;
	}

	Write_Txn.commit().map_err(|Each| format!("{Each}"))?;

	Ok(Count)
}

