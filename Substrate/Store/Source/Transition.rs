//! # LibraryStore::Transition: a legal provider edge for a surface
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

	Table: Transition,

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

	Defaults: Defaults_Decl(),

	Validate: |_Store: &std::path::Path, Each: &Type| {
		Operational::Seal::Require(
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

		Operational::Seal::One_Of("transition", &Each.ID, "from", &Each.From, &Kinds)?;

		Operational::Seal::One_Of("transition", &Each.ID, "to", &Each.To, &Kinds)?;

		if Each.From == Each.To {
			return Err(format!(
				"transition `{}` moves `{}` to itself",

				Each.ID, Each.From
			));
		}

		Operational::Seal::Sealed(
			"transition",

			&Each.ID,

			&Each.Digest,

			&Digest_For(Each),
		)?;

		Ok(())
	},

	Message: "every transition names its id, surface, from, event, to, guard and digest",
}

/// SHA-256 over the transition's identity, endpoints and guard.
pub fn Digest_For(Each:&Type) -> String {

	Operational::Seal::Digest(&[
		&Each.ID,

		&Each.Surface,

		&Each.From,

		&Each.Event,

		&Each.To,

		&Each.Guard,
	])
}

/// The first transition matching one surface (its id or `*`), source kind and
/// event, or `None` when the machine has no such edge.
pub fn Next<'a>(
	Rows:&'a [Type],

	Surface:&str,

	From:&str,

	Event:&str,
) -> Option<&'a Type> {

	Rows.iter().find(|Each| {
		(Each.Surface == Surface || Each.Surface == "*")

			&& Each.From == From
			&& Each.Event == Event
	})
}

/// The provider state machine's default edges: mock to native and back,
/// mock to upstream, native back to upstream.
fn Defaults_Decl() -> Vec<Type> {

	let Row = |ID:&str, From:&str, Event:&str, To:&str, Guard:&str| {
		let mut Each = Type {
			Derivation:String::from("Store::Transition::Defaults"),

			Digest:String::new(),

			Event:String::from(Event),

			From:String::from(From),

			Guard:String::from(Guard),

			ID:String::from(ID),

			Surface:String::from("*"),

			To:String::from(To),
		};

		Each.Digest = Digest_For(&Each);

		Each
	};

	vec![
		Row(
			"Emulated-to-Native",

			"Emulated",

			"Handler_Exists",

			"Native",

			"Handler_Exists && Tests_Pass && Capability.Compiled",
		),

		Row(
			"Native-to-Emulated",

			"Native",

			"Handler_Failed",

			"Emulated",

			"!Tests_Pass",
		),

		Row(
			"Emulated-to-Upstream",

			"Emulated",

			"Upstream_Available",

			"Upstream",

			"Upstream_Available",
		),

		Row(
			"Native-to-Upstream",

			"Native",

			"Retire_Native",

			"Upstream",

			"!Capability.Compiled",
		),
	]
}
