//! # LibraryStore::Host_Provider: one host's binding of the host contract ports
//!
//! ## Contract
//!
//! - `Host_Provider` rows `{ ID, Contract, Bindings, Requires, Tokens, Owner,
//!   State, Digest }` MUST record one host implementation: `Port=Expression`
//!   bindings, required crates/plugins, absent tokens, owner and state
//!   (`Active`, `Retired`, `Rollback`); rows are self-sealing.
//! - A provider without id, contract, owner or binding, a malformed/duplicate
//!   binding, a state outside the three, an unknown contract or a mismatched
//!   digest MUST be refused.
//!
//! ## Limits
//!
//! - The same `Host.*` template compiles against another host by adding a row.
//! - Retiring keeps the row as evidence; swap is reversible, override is
//!   separate.

Family! {

	Host_Provider,

	Schema: "Land.Knowledge.HostProvider/dev",

	Table: Tabular::Storage::Table::Host::Adapter::Host_Provider::Const,

	Title: "HostProviders",

	Projection: "host_providers",

	Key_Mode: Summary,

	Field {
		/// Stable provider id (the host name, `Tauri`).
		ID: String,

		/// The `Host_Contract` id it binds.
		Contract: String,

		/// `Port=Expression` bindings, one per port.
		Bindings: Vec<String>,

		/// Crates or plugins the provider requires.
		Requires: Vec<String>,

		/// Strings that must be absent when the provider is not selected.
		Tokens: Vec<String>,

		/// The Element that owns the provider.
		Owner: String,

		/// `Active` | `Retired` | `Rollback`.
		State: String,

		/// SHA-256 over `ID|Contract|Bindings|Requires|Tokens|Owner|State`.
		Digest: String,
	},

	Key: |Each: &Type| Each.ID.clone(),

	Defaults: Defaults_Decl::Fn(),

	Validate: |Store: &std::path::Path, Each: &Type| {
		Operational::Seal::Require::Fn(
			"a host provider",

			&[
				("Id", &Each.ID),

				("Contract", &Each.Contract),

				("Owner", &Each.Owner),
			],
		)?;

		Operational::Seal::One_Of::Fn(
			"host provider",

			&Each.ID,

			"state",

			&Each.State,

			&["Active", "Retired", "Rollback"],
		)?;

		if Each.Bindings.is_empty() {
			return Err(format!(
				"host provider `{}` binds no port",

				Each.ID
			));
		}

		let mut Seen:bbtree::unsync::BBTreeSet<String> =
			bbtree::unsync::BBTreeSet::new();

		for Binding in &Each.Bindings {
			let Some((Port, Expr)) = Binding.split_once('=') else {
				return Err(format!(
					"host provider `{}` binding `{Binding}` is not Port=Expression",

					Each.ID
				));
			};

			if Port.trim().is_empty() || Expr.trim().is_empty() {
				return Err(format!(
					"host provider `{}` binding `{Binding}` needs a port and an expression",

					Each.ID
				));
			}

			S!(Guard(
				Seen.insert(Port.trim().to_string()),

				format!(
					"host provider `{}` repeats port `{Port}`",

					Each.ID
				)
			));
		}

		let Known = crate::Interface::Host::Declaration::Contract::Defaults()
			.iter()
			.any(|One| One.ID == Each.Contract)

			|| crate::Foundation::Seal::Known(Store, Tabular::Storage::Table::Host::Adapter::Host_Contract::Const, &Each.Contract);

		S!(Guard(
			Known,

			format!(
				"host provider `{}` names unknown contract `{}`",

				Each.ID, Each.Contract
			)
		));

		Operational::Seal::Sealed::Fn(
			"host provider",

			&Each.ID,

			&Each.Digest,

			&Digest_For::Fn(Each),
		)?;

		Ok(())
	},

	Message: "every host provider names its id, contract, bindings, requires, tokens, owner, state and digest",
}

#[path = "Provider/Digest_For.rs"]
pub mod Digest_For;

#[path = "Provider/Binding_For.rs"]
pub mod Binding_For;

#[path = "Provider/Bindings_Of.rs"]
pub mod Bindings_Of;

#[path = "Provider/Missing_Ports.rs"]
pub mod Missing_Ports;

#[path = "Provider/Active.rs"]
pub mod Active;

#[path = "Provider/Resolve.rs"]
pub mod Resolve;

#[path = "Provider/Binding.rs"]
pub mod Binding;

#[path = "Provider/Defaults_Decl.rs"]
pub mod Defaults_Decl;

