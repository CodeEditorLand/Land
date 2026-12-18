//! # Store::Transition: a legal provider edge for a surface
//!
//! ## What this is
//!
//! `Transition` rows: `{ Id, Surface, From, Event, To, Guard, Derivation,
//! Digest }` - one legal edge of a surface's provider state machine: from
//! `From` to `To` on `Event`, guarded by a `Define` expression. `Surface` is a
//! provider id or `*` for every surface. The row is self-sealing.
//!
//! ## Why it exists
//!
//! The provider states (`Emulated`, `Native`, `Upstream`, `Remote`,
//! `Discard`) move only along declared edges: a mock becomes native when a
//! handler exists and its tests pass; a native provider falls back to a mock
//! when a test fails; a capability can retire back to upstream. As rows, the
//! machine is gateable (`Provider_State_Machine_Acyclic`) and the build state
//! evaluates the guards to literals.
//!
//! ## What it refuses
//!
//! - A transition without an id, surface, from, event or to.
//! - A `From` or `To` outside `Native`, `Upstream`, `Emulated`, `Remote`,
//!   `Discard`.
//! - A digest that does not match the row.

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
		Id: String,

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

		/// SHA-256 over `Id|Surface|From|Event|To|Guard`.
		Digest: String,
	},

	Key: |Each: &Type| Each.Id.clone(),

	Defaults: Defaults_Decl(),

	Validate: |_Store: &std::path::Path, Each: &Type| {
		crate::Seal::Require(
			"a transition",

			&[
				("Id", &Each.Id),

				("Surface", &Each.Surface),

				("From", &Each.From),

				("Event", &Each.Event),

				("To", &Each.To),
			],
		)?;

		let Kinds = ["Native", "Upstream", "Emulated", "Remote", "Discard"];

		crate::Seal::One_Of("transition", &Each.Id, "from", &Each.From, &Kinds)?;

		crate::Seal::One_Of("transition", &Each.Id, "to", &Each.To, &Kinds)?;

		if Each.From == Each.To {
			return Err(format!(
				"transition `{}` moves `{}` to itself",

				Each.Id, Each.From
			));
		}

		crate::Seal::Sealed(
			"transition",

			&Each.Id,

			&Each.Digest,

			&Digest_For(Each),
		)?;

		Ok(())
	},

	Message: "every transition names its id, surface, from, event, to, guard and digest",
}

/// SHA-256 over the transition's identity, endpoints and guard.
pub fn Digest_For(Each:&Type) -> String {
	crate::Seal::Digest(&[
		&Each.Id,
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
	let Row = |Id:&str, From:&str, Event:&str, To:&str, Guard:&str| {
		let mut Each = Type {
			Id:String::from(Id),

			Surface:String::from("*"),

			From:String::from(From),

			Event:String::from(Event),

			To:String::from(To),

			Guard:String::from(Guard),

			Derivation:String::from("Store::Transition::Defaults"),

			Digest:String::new(),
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
