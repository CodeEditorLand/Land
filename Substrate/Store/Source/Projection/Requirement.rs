//! # LibraryStore::Projection::Requirement: what must hold of a landed factor, procedurally generated
//!
//! ## Contract
//!
//! - `Requirement` rows MUST record one obligation per generated subject:
//!   predicate, expected value, gate and status (`Satisfied`, `Open`,
//!   `Refused`, `Waived`, or `Declared` for an authored declaration).
//! - A requirement without an element, id, subject, predicate, expected value,
//!   gate or status MUST be refused; rows and metadata MUST be replaced in one
//!   transaction.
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
		Operational::Seal::Require::Fn(
			"a requirement",

			&[
				("Element", &Each.Element),

				("ID", &Each.ID),

				("Subject", &Each.Subject),

				("Predicate", &Each.Predicate),

				("Expected", &Each.Expected),

				("Gate", &Each.Gate),

				("Status", &Each.Status),
			],
		)?;

		Operational::Seal::One_Of::Fn(
			"requirement",

			&Each.ID,

			"status",

			&Each.Status,

			&["Satisfied", "Open", "Refused", "Waived", "Declared"],
		)?;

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

#[cfg(test)]
mod Tests {
	use super::*;

	#[test]
	fn Refuse_Incomplete_Requirements_And_Accept_Only_The_Closed_Status_Family() {
		let Store = Path::new("");

		let Complete = Type {
			Element:String::from("Store"),

			Expected:String::from("digest"),

			Gate:String::from("Model::Gate"),

			ID:String::from("Rail_Coverage"),

			Predicate:String::from("Projection_Current"),

			Source:String::from("plan:Store:Requirement"),

			Status:String::from("Open"),

			Subject:String::from("Substrate/Store/Model/Rails.md"),
		};

		assert!(Validate(Store, &Complete).is_ok());

		for Missing in [
			"Element",

			"ID",

			"Subject",

			"Predicate",

			"Expected",

			"Gate",

			"Status",
		] {
			let mut Each = Complete.clone();

			match Missing {
				"Element" => Each.Element.clear(),

				"ID" => Each.ID.clear(),

				"Subject" => Each.Subject.clear(),

				"Predicate" => Each.Predicate.clear(),

				"Expected" => Each.Expected.clear(),

				"Gate" => Each.Gate.clear(),

				"Status" => Each.Status.clear(),

				_ => unreachable!(),
			}

			assert!(
				Validate(Store, &Each).is_err(),

				"a requirement without {Missing} must be refused"
			);
		}

		let mut Unknown = Complete.clone();

		Unknown.Status = String::from("Perhaps");

		assert!(
			Validate(Store, &Unknown).is_err(),

			"a requirement with an unknown status must be refused"
		);

		for Known in ["Satisfied", "Open", "Refused", "Waived", "Declared"] {
			let mut Each = Complete.clone();

			Each.Status = String::from(Known);

			assert!(
				Validate(Store, &Each).is_ok(),

				"status {Known} is accepted"
			);
		}

		assert!(Carrier::NoticeStatus::From_Str("Declared").is_some());

		assert!(Carrier::NoticeStatus::From_Str("Perhaps").is_none());
	}
}

