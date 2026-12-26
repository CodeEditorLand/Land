//! # LibraryStore::Projection::Requirement: what must hold of a landed factor, procedurally generated
//!
//! ## Contract
//!
//! - `Requirement` rows MUST record one obligation per generated subject:
//!   predicate, expected value, gate and status (`Satisfied`, `Open`,
//!   `Refused`, `Waived`).
//! - A requirement without a subject or gate MUST be refused; rows and metadata
//!   MUST be replaced in one transaction.
//!
//! ## Limits
//!
//! - The plan that generates a factor also generates its requirement; the gate
//!   decides and the receipt records.
//! - No hand-written acceptance-criteria table.
//! - A row that does not decode: reported with its key, never skipped.

Family! {

	Requirement,

	Schema: "Land.Knowledge.Requirement/dev",

	Table: Tabular::Storage::Table::Contract::Service::Requirement::Const,

	Title: "Requirement",

	Projection: "requirement",

	Scope_By: Element,

	Field {
		/// The Element that owns the requirement.
		Element: String,

		/// The requirement id within the Element.
		ID: String,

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

	Key: |Each: &Type| format!("{}/{}", Each.Element, Each.ID),

	Defaults: Vec::new(),

	Validate: |_Store: &std::path::Path, Each: &Type| {
		if Each.Element.is_empty() || Each.ID.is_empty() {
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

	Requirement:&[Type],

	Derivation:&str,

	Projection:&str,
) -> Result<usize, String> {

	let Count = Write(Store, Requirement)?;

	let Metadata = serde_json::json!({
		"Derivation":Derivation,
		"Projection":Projection,
		"Row":Requirement.len(),
		"Schema":SCHEMA,
		"Scope":"global",
	});

	crate::Foundation::Family::Write_Metadata::Fn(
		Store,

		&Table::Metadata_For::Fn(Projection),

		&Metadata,
	)?;

	Ok(Count)
}

use std::path::Path;

use Tabular::Storage::Table;
