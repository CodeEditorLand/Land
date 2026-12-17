//! # Store::Export: one step of the export operating procedure
//!
//! ## What this is
//!
//! `Export` rows: `{ Id, Profile, Input, Digest, Command, Gate, Outcome,
//! Receipt }` - one step record for each hook of the `Procedure/Export` port:
//! what it ran over, what it produced, which gate judged it and how it settled.
//!
//! ## Why it exists
//!
//! The export procedure is a lifecycle port plus per-hook step records, not a
//! hand-ordered transaction. Each hook writes one row naming its input, digest,
//! command, gate and outcome, so the procedure can be read, verified and
//! re-run from the store instead of from a caller's local variables.
//!
//! ## What it refuses
//!
//! - A step without an id or profile: refused at write.
//! - An outcome outside `Pending`, `Ran`, `Refused` or `Settled`: refused at
//!   write, naming the outcome.

Family! {

	Export,

	Schema: "Land.Knowledge.Export/dev",

	Table: Export,

	Title: "Exports",

	Projection: "exports",

	Fields {
		Id: String,

		Profile: String,

		Input: String,

		Digest: String,

		Command: String,

		Gate: String,

		Outcome: String,

		Receipt: String,
	},

	Key: |Each: &Type| Each.Id.clone(),

	Defaults: Vec::new(),

	Validate: |_Store: &std::path::Path, Each: &Type| {
		if Each.Id.is_empty() || Each.Profile.is_empty() {
			return Err(String::from(
				"an export step needs an id and a profile",
			));
		}

		match Each.Outcome.as_str() {
			"Pending" | "Ran" | "Refused" | "Settled" => Ok(()),

			Other => Err(format!(
				"export step `{}` has unknown outcome `{Other}`",
				Each.Id
			)),
		}
	},

	Message: "every Export step names its id, profile, input, digest, command, gate, outcome and receipt",
}
