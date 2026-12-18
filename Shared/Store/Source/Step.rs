//! # Store::Step: one step of a procedure operating procedure
//!
//! ## What this is
//!
//! `Step` rows: `{ Id, Procedure, Profile, Input, Digest, Command, Gate,
//! Outcome, Receipt }` - one step record for each hook of a procedure's port:
//! what it ran over, what it produced, which gate judged it and how it
//! settled. `Id` is `<Port.Id>/<Hook>` (e.g. `Procedure/Export/resolve`),
//! `Procedure` is the port id.
//!
//! ## Why it exists
//!
//! The export procedure is a lifecycle port plus per-hook step records, not a
//! hand-ordered transaction. Each hook writes one row naming its input, digest,
//! command, gate and outcome, so any procedure (export, infer, ...) can be
//! read, verified and re-run from the store instead of from a caller's local
//! variables. The plan, transitions and receipt derivation live in
//! `Store::Procedure`.
//!
//! ## What it refuses
//!
//! - A step without an id, a procedure or a profile: refused at write.
//! - An outcome outside `Pending`, `Ran`, `Refused` or `Settled`: refused at
//!   write, naming the outcome.

Family! {

	Step,

	Schema: "Land.Knowledge.Step/dev",

	Table: Step,

	Title: "Steps",

	Projection: "steps",

	Visibility: Internal,

	Fields {
		Id: String,

		Procedure: String,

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
		if Each.Id.is_empty()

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

				Each.Id
			)),
		}
	},

	Message: "every step names its id, procedure, profile, input, digest, command, gate, outcome and receipt",
}
