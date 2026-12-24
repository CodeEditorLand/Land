//! # LibraryStore::Workflow::Obligation: the improper mechanism a workaround is caused by
//!
//! ## Contract
//!
//! - `Obligation` rows MUST record one improper mechanism: element, subject,
//!   detail, gate and status (`Open`/`Closed`).
//! - An obligation without element, subject, detail or gate, or a status
//!   outside the two, MUST be refused.
//!
//! ## Limits
//!
//! - A workaround's `Cause` MUST resolve to a declared obligation row, never a
//!   free string.
//! - The retirement gate fails while a `Closed` obligation still has an open
//!   workaround.

Family! {

	Obligation,

	Schema: "Land.Knowledge.Obligation/dev",

	Table: Tabular::Storage::Table::Structure::Record::Obligation::Const,

	Title: "Obligations",

	Projection: "obligations",

	Field {
		/// Stable identity of the obligation.
		ID: String,

		/// The Element that owns the improper mechanism.
		Element: String,

		/// The mechanism or selector at fault.
		Subject: String,

		/// What is improper and what a fix must do.
		Detail: String,

		/// The gate that decides the obligation.
		Gate: String,

		/// `Open` or `Closed`.
		Status: String,
	},

	Key: |Each: &Type| Each.ID.clone(),

	Defaults: Vec::new(),

	Validate: |_Store: &std::path::Path, Each: &Type| {
		Operational::Seal::Require::Fn(
			"an obligation",

			&[
				("Id", &Each.ID),

				("Element", &Each.Element),

				("Subject", &Each.Subject),

				("Detail", &Each.Detail),

				("Gate", &Each.Gate),
			],
		)?;

		match Each.Status.as_str() {
			"Open" | "Closed" => {},

			Other => {
				return Err(format!(
					"obligation {} has unknown status `{Other}`",

					Each.ID
				));
			},
		}

		Ok(())
	},

	Message: "every obligation names its id, element, subject, detail, gate and status",
}
