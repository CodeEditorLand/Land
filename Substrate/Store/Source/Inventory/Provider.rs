//! # LibraryStore::Inventory::Provider: one surface's active provider kind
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
//! - `Swallow_Rules` maps active provider rows to the `SwallowMap` rule tuples.
//!   The emitted `Swallow/<pattern>` policy rows live in the generated
//!   DispatchGraph
//!   (`Element/Mountain/Configuration/Generated/Transport/DispatchGraph.rs`),
//!   emitted by `Maintain.Codegen.Transport` from `Common::Route::Swallow` and
//!   consumed by `Element/Mountain/Configuration/Source/Shim/SwallowMap.rs`;
//!   this crate prints no TypeScript.

Family! {

	Provider,

	Schema: "Land.Knowledge.Provider/dev",

	Table: Tabular::Storage::Table::S2::Flow::Provider::Const,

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

	Defaults: Defaults_Decl::Fn(),

	Validate: |_Store: &std::path::Path, Each: &Type| {
		Operational::Seal::Require::Fn(
			"a provider",

			&[
				("ID", &Each.ID),

				("Plane", &Each.Plane),

				("Channel", &Each.Channel),

				("Owner", &Each.Owner),

				("Kind", &Each.Kind),
			],
		)?;

		Operational::Seal::One_Of::Fn(
			"provider",

			&Each.ID,

			"kind",

			&Each.Kind,

			&["Native", "Upstream", "Emulated", "Remote", "Discard"],
		)?;

		Operational::Seal::One_Of::Fn(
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

		Operational::Seal::Sealed::Fn(
			"provider",

			&Each.ID,

			&Each.Digest,

			&Digest_For::Fn(Each),
		)?;

		Ok(())
	},

	Message: "every provider names its id, plane, channel, kind, owner, state and digest",
}

#[path = "Provider/ID_Of.rs"]
pub mod ID_Of;

#[path = "Provider/Digest_For.rs"]
pub mod Digest_For;

#[path = "Provider/Swallow_Rules.rs"]
pub mod Swallow_Rules;

#[path = "Provider/Defaults_Decl.rs"]
pub mod Defaults_Decl;
