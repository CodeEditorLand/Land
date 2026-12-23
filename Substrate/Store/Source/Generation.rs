//! # LibraryStore::Generation: the generation ledger, effect and artifact machine
//!
//! ## Contract
//!
//! - `Generation` rows `{ ID, Owner, Inputs, Output, Renderer, Producer, Status
//!   }` MUST record one generated artifact, its owner root, its inputs, its
//!   output path, its renderer, its provenance producer and its lifecycle
//!   status.
//! - `Effect::Enum`: the closed generation effect vocabulary `Write`, `Delete`,
//!   `Record` and `Watch`; a pure value, never executed here.
//! - `Effect::Apply::Fn`: the effect interpreter; it validates the effect,
//!   drives the caller's single write `Stage` for `Write`/`Delete`, writes a
//!   `Receipt` row for `Record` when not a dry run, and returns a watch intent
//!   for `Watch`. A dry run never writes, deletes or records.
//! - `Artifact::Machine<K>`: the generic generation state machine over a
//!   `Artifact::Kind`; it advances through the authored `Generation` machine
//!   rows via `Machine::Advance::Fn` and emits an `Effect::Enum` on commit.
//! - `MUST` keep the effect vocabulary pure: `Effect::Enum` carries only owned
//!   data and pure accessors; `Effect::Apply` is the one interpreter that reads
//!   the stage, the receipt store and the filesystem (mechanism: `Effect::Enum`
//!   has no I/O imports and `Apply` owns the execution).
//! - `MUST` drive every lifecycle transition through the authored `Generation`
//!   rows, not a second hard-coded table (mechanism: `Machine::Advance::Fn`).
//! - Refuses a row without an id, owner, output, renderer or producer and a
//!   status outside the lifecycle states (mechanism: `Validate`).
//!
//! ## Limits
//!
//! - Does not own the write stage; `Effect::Apply` delegates writes and deletes
//!   to the caller's `Stage` (Maintain's codegen stage uses
//!   `Eliminate::Emit::Form_Checked`, `Codegen::Table::Validate_At` and
//!   `TypeCheck::Gate`, and `Hosted::File::WriteChanged`).
//! - Does not own the artifact's typed input or renderer; `Artifact::Kind` is
//!   supplied by the generator.
//! - A dry run maps a changed comparison to `Unchanged` because no write
//!   happens; the record still names the comparison.
//!
//! Because: one authored generation machine, one pure effect vocabulary and
//! one generic artifact reducer replace per-generator text splicing and
//! per-generator write decisions.

pub mod Artifact;

pub mod Effect;

Family! {

	Generation,

	Schema: "Land.Knowledge.Generation/dev",

	Table: Generation,

	Title: "Generations",

	Projection: "generations",

	Visibility: Internal,

	Key_Mode: Summary,

	Field {
		/// The generator id (`Reverse`, `Services`, ...).
		ID: String,

		/// The owner root the generator writes under.
		Owner: String,

		/// The comma-separated inputs the generator reads.
		Inputs: String,

		/// The output path relative to the Land root.
		Output: String,

		/// The renderer the generator delegates to (`tsrs`, `Rust`, `JSON`).
		Renderer: String,

		/// The provenance producer stamped on the output.
		Producer: String,

		/// The lifecycle status (`Planned`, `Derived`, ...).
		Status: String,
	},

	Key: |Each: &Type| Each.ID.clone(),

	Defaults: Vec::new(),

	Validate: |_Store: &std::path::Path, Each: &Type| {
		if Each.ID.is_empty()

			|| Each.Owner.is_empty()

			|| Each.Output.is_empty()

			|| Each.Renderer.is_empty()

			|| Each.Producer.is_empty()

		{
			return Err(String::from(
				"a generation needs an id, owner, output, renderer and producer",
			));
		}

		let Allowed = [
			"Discovered",

			"Planned",

			"Derived",

			"Rendered",

			"Validated",

			"Compared",

			"Written",

			"Unchanged",

			"Verified",

			"Failed",
		];

		if !Allowed.contains(&Each.Status.as_str()) {
			return Err(format!(
				"generation `{}` has unknown status `{}`",

				Each.ID, Each.Status
			));
		}

		Ok(())
	},

	Message: "every generation names its id, owner, inputs, output, renderer, producer and status",
}

/// The pure lifecycle transition for one generation state and event.
///
/// # Errors
///
/// Returns the named refusal when the authored `Generation` rows have no such
/// transition.
pub fn Advance(From:&str, Event:&str) -> Result<String, String> {
	crate::Machine::Advance::Fn(
		&crate::Machine::Defaults(),
		"Generation",
		From,
		Event,
	)
}

/// The sorted, deduplicated lifecycle states of the `Generation` machine.
pub fn States() -> Vec<String> {
	crate::Machine::States::Fn(&crate::Machine::Defaults(), "Generation")
}
