//! # LibraryStore::Interface::Host::Declaration::Template: a host implementation as a reversible template
//!
//! ## Contract
//!
//! - `HostTemplate` rows `{ ID, Contract, Host, Ports, Bindings,
//!   Implementation, State, Digest }` MUST record one host implementation as
//!   data; `State` is `Active`, `Retired` or `Overload`; rows are self-sealing.
//! - A template without id, contract, host, implementation or state, or a state
//!   outside the three, MUST be refused.
//!
//! ## Limits
//!
//! - `Overload` derives another host's template from the same ports;
//!   `Binding_For` resolves one port.
//! - `HostSubstitution` swaps hosts reversibly with a rollback row; a malformed
//!   binding or mismatched digest is refused.
//! - Every Tauri template binding names the bridge-installed host seam
//!   (`globalThis.__LAND_HOST__?.<Port>`); the route's bridge provides either
//!   Tauri IPC or `Vine.RendererService`, so Rest's boot/IPC programs never
//!   hardcode `__TAURI_INTERNALS__` or the removed eager `__TAURI__` global API
//!   bundle. Optional ports are absent on the host object and resolve to
//!   `undefined` through optional chaining.

Family! {

	HostTemplate,

	Schema: "Land.Knowledge.HostTemplate/dev",

	Table: Tabular::Storage::Table::Host::Adapter::HostTemplate::Const,

	Title: "HostTemplates",

	Projection: "host_templates",

	Key_Mode: Summary,

	Field {
		/// Canonical key `HostTemplate/<Host>/<Contract>`.
		ID: String,

		/// The contract the template implements (`IPC`, `FileSystem`, ...).
		Contract: String,

		/// The host (`Tauri`, `Web`, `Mock`, ...).
		Host: String,

		/// The ports the template serves.
		Ports: Vec<String>,

		/// The binding expression per port, each `Port=Binding`.
		Bindings: Vec<String>,

		/// The implementing module/symbol.
		Implementation: String,

		/// `Active` | `Retired` | `Overload`.
		State: String,

		/// SHA-256 over the template's identity, ports, bindings and state.
		Digest: String,
	},

	Key: |Each: &Type| Each.ID.clone(),

	Defaults: Defaults_Decl::Fn(),

	Validate: |_Store: &std::path::Path, Each: &Type| {
		Operational::Seal::Require::Fn(
			"a host template",

			&[
				("Id", &Each.ID),

				("Contract", &Each.Contract),

				("Host", &Each.Host),

				("Implementation", &Each.Implementation),

				("State", &Each.State),
			],
		)?;

		Operational::Seal::One_Of::Fn(
			"host template",

			&Each.ID,

			"state",

			&Each.State,

			&["Active", "Retired", "Overload"],
		)?;

		for Binding in &Each.Bindings {
			S!(Guard(
				Binding.contains('='),

				format!(
					"host template `{}` binding `{Binding}` is not Port=Binding",

					Each.ID
				)
			));
		}

		Operational::Seal::Sealed::Fn(
			"host template",

			&Each.ID,

			&Each.Digest,

			&Digest_For::Fn(Each),
		)?;

		Ok(())
	},

	Message: "every host template names its id, contract, host, ports, bindings, implementation, state and digest",
}

#[path = "Template/ID_Of.rs"]
pub mod ID_Of;

#[path = "Template/Digest_For.rs"]
pub mod Digest_For;

#[path = "Template/Binding_For.rs"]
pub mod Binding_For;

#[path = "Template/Overload.rs"]
pub mod Overload;

#[path = "Template/Substitute.rs"]
pub mod Substitute;

#[path = "Template/Provider_For.rs"]
pub mod Provider_For;

#[path = "Template/Defaults_Decl.rs"]
pub mod Defaults_Decl;
