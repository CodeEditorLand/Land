//! # LibraryStore::Provider: one surface's active provider kind
//!
//! ## Contract
//!
//! - `Provider` rows `{ ID, Plane, Channel, Method, Kind, Handler, Mock, Owner,
//!   State, Checks, Digest }` MUST record one provider per surface; `Kind` is
//!   `Native`, `Upstream`, `Emulated`, `Remote` or `Discard`; rows are
//!   self-sealing.
//! - A provider without id, plane, channel, owner or kind, or a kind outside
//!   the five, MUST be refused.
//!
//! ## Limits
//!
//! - `Provider::Evaluate` selects the kind from build state; `Transition`
//!   records legal edges; `SwallowMap`/`NativeBus` read one authority.
//! - No hand-kept provider tables: the rows are derived by
//!   `Maintain::Derive::Provider` from `Common::Route::Swallow`; `Store` sits
//!   below both crates, so `Provider::Defaults()` is empty and exists only for
//!   the store contract. A state outside `Active`/`Retired` or a mismatched
//!   digest is refused.

Family! {

	Provider,

	Schema: "Land.Knowledge.Provider/dev",

	Table: Provider,

	Title: "Providers",

	Projection: "providers",

	Key_Mode: Summary,

	Field {
		/// Canonical key `Plane/Channel/Method` (method may be empty).
		ID: String,

		/// The plane (`RendererMain`, `ExtHostMain`, `Tauri`, ...).
		Plane: String,

		/// The channel or command id.
		Channel: String,

		/// The method or event name, empty when channel-level.
		Method: String,

		/// `Native` | `Upstream` | `Emulated` | `Remote` | `Discard`.
		Kind: String,

		/// The handler that serves the surface (module/symbol).
		Handler: String,

		/// The mock or fixture used when the kind is `Emulated`.
		Mock: String,

		/// The Element or service that owns the provider.
		Owner: String,

		/// `Active` | `Retired`.
		State: String,

		/// Checks that must pass for the provider to be admitted.
		Checks: Vec<String>,

		/// SHA-256 over the provider's identity, kind, handler and state.
		Digest: String,
	},

	Key: |Each: &Type| Each.ID.clone(),

	Defaults: Defaults_Decl(),

	Validate: |_Store: &std::path::Path, Each: &Type| {
		Operational::Seal::Require(
			"a provider",

			&[
				("Id", &Each.ID),

				("Plane", &Each.Plane),

				("Channel", &Each.Channel),

				("Owner", &Each.Owner),

				("Kind", &Each.Kind),
			],
		)?;

		Operational::Seal::One_Of(
			"provider",

			&Each.ID,

			"kind",

			&Each.Kind,

			&["Native", "Upstream", "Emulated", "Remote", "Discard"],
		)?;

		Operational::Seal::One_Of(
			"provider",

			&Each.ID,

			"state",

			&Each.State,

			&["Active", "Retired"],
		)?;

		if Each.Kind == "Emulated" && Each.Mock.is_empty() {
			return Err(format!(
				"provider `{}` is Emulated but names no mock",

				Each.ID
			));
		}

		Operational::Seal::Sealed(
			"provider",

			&Each.ID,

			&Each.Digest,

			&Digest_For(Each),
		)?;

		Ok(())
	},

	Message: "every provider names its id, plane, channel, kind, owner, state and digest",
}

/// The canonical id of one provider surface.
pub fn Id_Of(Plane:&str, Channel:&str, Method:&str) -> String {

	match Method.is_empty() {
		true => format!("{Plane}/{Channel}"),

		false => format!("{Plane}/{Channel}/{Method}"),
	}
}

/// SHA-256 over the provider's identity, kind, handler, mock, owner, state
/// and checks.
pub fn Digest_For(Each:&Type) -> String {

	let mut Checks = Each.Checks.clone();

	Checks.sort();

	let Checks = Checks.join(",");

	Operational::Seal::Digest(&[
		&Each.ID,

		&Each.Plane,

		&Each.Channel,

		&Each.Method,

		&Each.Kind,

		&Each.Handler,

		&Each.Mock,

		&Each.Owner,

		&Each.State,

		&Checks,
	])
}

/// The runtime shim rule each active provider maps to:
/// `(pattern, action, redirect_to)` for `SwallowMap`, sorted by pattern.
/// `Native`/`Remote` swallow to the owner, `Emulated` swallows to the
/// emulated target, `Upstream` passes through, `Discard` drops.
pub fn Swallow_Rules(Providers:&[Type]) -> Vec<(String, String, String)> {

	let mut Out:Vec<(String, String, String)> = Vec::new();

	for Each in Providers {
		if Each.State != "Active" {
			continue;
		}

		let (Action, Redirect) = match Each.Kind.as_str() {
			"Native" | "Remote" => ("SWALLOW", Each.Owner.as_str()),

			"Emulated" => ("SWALLOW", "Emulated"),

			"Upstream" => ("PASSTHROUGH", "None"),

			"Discard" => ("DISCARD", "None"),

			_ => continue,
		};

		Out.push((
			Each.Channel.clone(),

			String::from(Action),

			String::from(Redirect),
		));
	}

	Out.sort_by(|A, B| A.0.cmp(&B.0));

	Out
}

/// Render the `SwallowMap` rules as TypeScript text from the provider rows:
/// one `{ pattern, action, redirectTo }` entry per active provider, sorted by
/// pattern. The emitted file is a projection of the rows, not a hand table.
pub fn Swallow_Map_Text(Providers:&[Type]) -> String {

	let Rules = Swallow_Rules(Providers);

	let Entries:Vec<String> = Rules
		.iter()
		.map(|(Pattern, Action, Redirect)| {
			Hosted::TS::InlineObject::Fn(&[
				Hosted::TS::Property::Fn(
					"pattern",

					&Hosted::TS::Quote::Fn(Pattern),
				),

				Hosted::TS::Property::Fn(
					"action",

					&Hosted::TS::Quote::Fn(Action),
				),

				Hosted::TS::Property::Fn(
					"redirectTo",

					&Hosted::TS::Quote::Fn(Redirect),
				),
			])
		})
		.collect();

	let Declaration =
		Hosted::TS::Const::Fn("Rules", None, &Hosted::TS::Array::Fn(&Entries));

	Hosted::Line::End(&Hosted::TS::Export::Fn(&Declaration))
}

/// `Provider::Defaults()` is empty: the provider rows are derived by
/// `Maintain::Derive::Provider` from `Common::Route::Swallow`, and `Store`
/// cannot depend on `Common` or `Maintain`.
fn Defaults_Decl() -> Vec<Type> { Vec::new() }
