//! # Store::Obligation: the improper mechanism a workaround is caused by
//!
//! ## What this is
//!
//! `Obligation` rows: one record per improper mechanism an Element's walker,
//! digester, deriver or owner still has - its element, subject, detail, the
//! gate that decides it and its status (`Open` / `Closed`).
//!
//! ## Why it exists
//!
//! A workaround's `Cause` must resolve to a declared row, never a free string.
//! An obligation is that row: it names the mechanism to fix, and the
//! retirement gate fails while a `Closed` obligation still has an open
//! workaround row.
//!
//! ## What it refuses
//!
//! - An obligation without an element, subject, detail or gate.
//! - A status outside `Open`, `Closed`.

Family! {

	Obligation,

	Schema: "Land.Knowledge.Obligation/dev",

	Table: Obligation,

	Title: "Obligations",

	Projection: "obligations",

	Fields {
		/// Stable identity of the obligation.
		Id: String,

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

	Key: |Each: &Type| Each.Id.clone(),

	Defaults: Vec::new(),

	Validate: |_Store: &std::path::Path, Each: &Type| {
		for (Field, Value) in [
			("Id", &Each.Id),

			("Element", &Each.Element),

			("Subject", &Each.Subject),

			("Detail", &Each.Detail),

			("Gate", &Each.Gate),
		] {
			if Value.is_empty() {
				return Err(format!("an obligation needs a {Field}"));
			}
		}

		match Each.Status.as_str() {
			"Open" | "Closed" => {},

			Other => {
				return Err(format!(
					"obligation {} has unknown status `{Other}`",

					Each.Id
				));
			},
		}

		Ok(())
	},

	Message: "every obligation names its id, element, subject, detail, gate and status",
}
