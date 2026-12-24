//! # LibraryStore::Lifecycle::Transition: a legal provider edge for a surface
//!
//! ## Contract
//!
//! - `Transition` rows `{ ID, Surface, From, Event, To, Guard, Derivation,
//!   Digest }` MUST record one legal edge of a provider state machine;
//!   `Surface` is a provider id or `*`.
//! - A transition without id, surface, from, event or to MUST be refused;
//!   `From`/`To` MUST be in `Native`, `Upstream`, `Emulated`, `Remote`,
//!   `Discard`; digest MUST match the row.
//!
//! ## Limits
//!
//! - Rows are self-sealing; the machine is gateable
//!   (`Provider_State_Machine_Acyclic`).
//! - Guards evaluate to literals at build state; no runtime transition machine.

pub mod Derive;

Family! {

	Transition,

	Schema: "Land.Knowledge.Transition/dev",

	Table: Tabular::Storage::Table::S2::Flow::Transition::Const,

	Title: "Transition",

	Projection: "transition",

	Key_Mode: Summary,

	Field {
		/// Stable transition id (`Emulated-to-Native`).
		ID: String,

		/// The provider id this edge applies to, or `*` for every surface.
		Surface: String,

		/// The source kind.
		From: String,

		/// The event that triggers the edge.
		Event: String,

		/// The target kind.
		To: String,

		/// The `Define` guard expression; empty means unconditional.
		Guard: String,

		/// What produced this row.
		Derivation: String,

		/// SHA-256 over `ID|Surface|From|Event|To|Guard`.
		Digest: String,
	},

	Key: |Each: &Type| Each.ID.clone(),

	Defaults: Defaults_Decl::Fn(),

	Validate: |_Store: &std::path::Path, Each: &Type| {
		Operational::Seal::Require::Fn(
			"a transition",

			&[
				("Id", &Each.ID),

				("Surface", &Each.Surface),

				("From", &Each.From),

				("Event", &Each.Event),

				("To", &Each.To),
			],
		)?;

		let Kinds = ["Native", "Upstream", "Emulated", "Remote", "Discard"];

		Operational::Seal::One_Of::Fn("transition", &Each.ID, "from", &Each.From, &Kinds)?;

		Operational::Seal::One_Of::Fn("transition", &Each.ID, "to", &Each.To, &Kinds)?;

		if Each.From == Each.To {
			return Err(format!(
				"transition `{}` moves `{}` to itself",

				Each.ID, Each.From
			));
		}

		Operational::Seal::Sealed::Fn(
			"transition",

			&Each.ID,

			&Each.Digest,

			&Digest_For::Fn(Each),
		)?;

		Ok(())
	},

	Message: "every transition names its id, surface, from, event, to, guard and digest",
}

pub mod Digest_For;

pub mod Next;

pub mod Defaults_Decl;

