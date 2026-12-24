//! # LibraryStore::Workflow::Step: one step of a procedure operating procedure
//!
//! ## Contract
//!
//! - `Step` rows `{ ID, Procedure, Profile, Input, Digest, Command, Gate,
//!   Outcome, Receipt }` MUST record one step per procedure port hook; `ID` is
//!   `<Port.ID>/<Hook>`.
//! - A step without an id, procedure or profile MUST be refused at write; an
//!   outcome outside `Pending`, `Ran`, `Refused` or `Settled` MUST be refused
//!   naming the outcome.
//!
//! ## Limits
//!
//! - Lifecycle port plus per-hook step rows, not a hand-ordered transaction.
//! - Plan, transitions and receipt derivation live in
//!   `LibraryStore::Workflow::Procedure`.

Family! {

	Step,

	Schema: "Land.Knowledge.Step/dev",

	Table: Tabular::Storage::Table::Contract::Fact::Step::Const,

	Title: "Steps",

	Projection: "steps",

	Visibility: Internal,

	Field {
		ID: String,

		Procedure: String,

		Profile: String,

		Input: String,

		Digest: String,

		Command: String,

		Gate: String,

		Outcome: String,

		Receipt: String,
	},

	Key: |Each: &Type| Each.ID.clone(),

	Defaults: Vec::new(),

	Validate: |_Store: &std::path::Path, Each: &Type| {
		if Each.ID.is_empty()

			|| Each.Procedure.is_empty()

			|| Each.Profile.is_empty()

		{
			return Err(String::from(
				"a step needs an id, a procedure and a profile",
			));
		}

		match Each.Outcome.as_str() {
			"Pending" | "Ran" | "Refused" | "Settled" => Ok(()),

			Other => Err(format!(
				"step `{}` has unknown outcome `{Other}`",

				Each.ID
			)),
		}
	},

	Message: "every step names its id, procedure, profile, input, digest, command, gate, outcome and receipt",
}
