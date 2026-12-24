//! # LibraryStore::Host_Contract: the host-neutral ports a host provider binds
//!
//! ## Contract
//!
//! - `Host_Contract` rows `{ ID, Operations, Version, Digest }` MUST name the
//!   host-neutral platform ports; rows are self-sealing over
//!   `ID|Version|Operations`.
//! - A contract without id, version or operation, a repeated operation, or a
//!   mismatched digest MUST be refused.
//!
//! ## Limits
//!
//! - A template names `Host.Invoke`, never Tauri; `Host_Provider` is the
//!   host-specific side.
//! - A provider covers a contract or leaves a named hole; a second host is a
//!   second provider row.

Family! {

	Host_Contract,

	Schema: "Land.Knowledge.HostContract/dev",

	Table: Tabular::Storage::Table::Host::Adapter::Host_Contract::Const,

	Title: "HostContracts",

	Projection: "host_contracts",

	Key_Mode: Summary,

	Field {
		/// Stable contract id (`Host/Contract`).
		ID: String,

		/// The port names the contract requires.
		Operations: Vec<String>,

		/// The contract version.
		Version: String,

		/// SHA-256 over `ID|Version|Operations`.
		Digest: String,
	},

	Key: |Each: &Type| Each.ID.clone(),

	Defaults: Defaults_Decl::Fn(),

	Validate: |_Store: &std::path::Path, Each: &Type| {
		Operational::Seal::Require::Fn(
			"a host contract",

			&[("Id", &Each.ID), ("Version", &Each.Version)],
		)?;

		if Each.Operations.is_empty() {
			return Err(format!(
				"host contract `{}` declares no operation",

				Each.ID
			));
		}

		let mut Seen:bbtree::unsync::BBTreeSet<&str> =
			bbtree::unsync::BBTreeSet::new();

		for Operation in &Each.Operations {
			if Operation.is_empty() {
				return Err(format!(
					"host contract `{}` has an empty operation",

					Each.ID
				));
			}

			S!(Guard(
				Seen.insert(Operation.as_str()),

				format!(
					"host contract `{}` repeats operation `{Operation}`",

					Each.ID
				)
			));
		}

		Operational::Seal::Sealed::Fn(
			"host contract",

			&Each.ID,

			&Each.Digest,

			&Digest_For::Fn(Each),
		)?;

		Ok(())
	},

	Message: "every host contract names its id, operations, version and digest",
}

#[path = "Contract/Digest_For.rs"]
pub mod Digest_For;

#[path = "Contract/Ports.rs"]
pub mod Ports;

#[path = "Contract/Defaults_Decl.rs"]
pub mod Defaults_Decl;

