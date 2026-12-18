//! # Store::Provider: one surface's active provider kind
//!
//! ## What this is
//!
//! `Provider` rows: `{ Id, Plane, Channel, Method, Kind, Handler, Mock, Owner,
//! State, Checks, Digest }` - one record per surface `(Plane, Channel,
//! Method)`: which provider owns it (`Native`, `Upstream`, `Emulated`,
//! `Remote`, `Discard`), the handler and mock it uses, its owner and whether
//! the row is `Active` or `Retired`. The row is self-sealing.
//!
//! ## Why it exists
//!
//! The runtime shim already decides per IPC method between a native handler,
//! a passthrough and an emulated stub, but the decision lived in hand-kept
//! tables. As rows, `Provider::Evaluate` selects the kind from the build
//! state, `Transition` records the legal edges, and the generated
//! `SwallowMap`/`NativeBus` tables read one authority.
//!
//! ## What it refuses
//!
//! - A provider without an id, plane, channel, owner or kind.
//! - A kind outside `Native`, `Upstream`, `Emulated`, `Remote`, `Discard`.
//! - A state outside `Active`, `Retired`.
//! - A digest that does not match the row.

Family! {

	Provider,

	Schema: "Land.Knowledge.Provider/dev",

	Table: Provider,

	Title: "Providers",

	Projection: "providers",

	Key_Mode: Summary,

	Field {
		/// Canonical key `Plane/Channel/Method` (method may be empty).
		Id: String,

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

	Key: |Each: &Type| Each.Id.clone(),

	Defaults: Defaults_Decl(),

	Validate: |_Store: &std::path::Path, Each: &Type| {
		crate::Seal::Require(
			"a provider",

			&[
				("Id", &Each.Id),

				("Plane", &Each.Plane),

				("Channel", &Each.Channel),

				("Owner", &Each.Owner),

				("Kind", &Each.Kind),
			],
		)?;

		crate::Seal::One_Of(
			"provider",

			&Each.Id,

			"kind",

			&Each.Kind,

			&["Native", "Upstream", "Emulated", "Remote", "Discard"],
		)?;

		crate::Seal::One_Of(
			"provider",

			&Each.Id,

			"state",

			&Each.State,

			&["Active", "Retired"],
		)?;

		if Each.Kind == "Emulated" && Each.Mock.is_empty() {
			return Err(format!(
				"provider `{}` is Emulated but names no mock",

				Each.Id
			));
		}

		crate::Seal::Sealed(
			"provider",

			&Each.Id,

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

	crate::Seal::Digest(&[
		&Each.Id,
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

	let mut Out = String::from("export const Rules = [\n");

	for (Pattern, Action, Redirect) in Rules {
		Out.push_str(&format!(
			"\t{{ pattern: \"{Pattern}\", action: \"{Action}\", redirectTo: \
			 \"{Redirect}\" }},\n"
		));
	}

	Out.push_str("];\n");

	Out
}

/// The provider rows the inventory starts from: one native, one discarded
/// telemetry surface, one lifecycle method.
fn Defaults_Decl() -> Vec<Type> {
	let Row = |Plane:&str,

	           Channel:&str,

	           Method:&str,

	           Kind:&str,

	           Handler:&str,

	           Mock:&str,

	           Owner:&str| {
		let mut Each = Type {
			Id:Id_Of(Plane, Channel, Method),

			Plane:String::from(Plane),

			Channel:String::from(Channel),

			Method:String::from(Method),

			Kind:String::from(Kind),

			Handler:String::from(Handler),

			Mock:String::from(Mock),

			Owner:String::from(Owner),

			State:String::from("Active"),

			Checks:Vec::new(),

			Digest:String::new(),
		};

		Each.Digest = Digest_For(&Each);

		Each
	};

	vec![
		Row(
			"RendererMain",
			"statusbar:set",
			"",
			"Native",
			"Wind/Statusbar/Set",
			"",
			"Wind",
		),
		Row("RendererMain", "telemetry:*", "", "Discard", "", "", "Wind"),
		Row(
			"RendererMain",
			"MountainIPCInvoke",
			"lifecycle:advancePhase",
			"Native",
			"Mountain/NativeBus/Invoke",
			"",
			"Mountain",
		),
	]
}
