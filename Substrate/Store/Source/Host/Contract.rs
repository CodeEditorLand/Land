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

	Table: Host_Contract,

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

	Defaults: Defaults_Decl(),

	Validate: |_Store: &std::path::Path, Each: &Type| {
		Operational::Seal::Require(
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

		Operational::Seal::Sealed(
			"host contract",

			&Each.ID,

			&Each.Digest,

			&Digest_For(Each),
		)?;

		Ok(())
	},

	Message: "every host contract names its id, operations, version and digest",
}

/// SHA-256 over the contract's identity, version and sorted operations.
pub fn Digest_For(Each:&Type) -> String {

	let mut Operations = Each.Operations.clone();

	Operations.sort();

	let Operations = Operations.join(",");

	Operational::Seal::Digest(&[&Each.ID, &Each.Version, &Operations])
}

/// The host-neutral ports the core and the templates may call.
pub const Ports:&[&str] = &[
	"Invoke",

	"OpenWindow",

	"ReadFile",

	"WriteFile",

	"ShowDialog",

	"Clipboard",

	"Emit",

	"Listen",

	"Path",

	"Env",

	"Exit",
];

/// The declared host contract: one row naming the platform ports.
fn Defaults_Decl() -> Vec<Type> {

	let Operations:Vec<String> =
		Ports.iter().map(|Each| String::from(*Each)).collect();

	let mut Row = Type {
		Digest:String::new(),

		ID:String::from("Host/Contract"),

		Operations,

		Version:String::from("1"),
	};

	Row.Digest = Digest_For(&Row);

	vec![Row]
}
