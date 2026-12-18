//! # Store::Host_Contract: the host-neutral ports a host provider binds
//!
//! ## What this is
//!
//! `Host_Contract` rows: `{ Id, Operations, Version, Digest }` - one contract
//! naming the platform ports the core and the templates may call (`Invoke`,
//! `OpenWindow`, `ReadFile`, `WriteFile`, `ShowDialog`, `Clipboard`, `Emit`,
//! `Listen`, `Path`, `Env`, `Exit`). The row is self-sealing over
//! `Id|Version|Operations`.
//!
//! ## Why it exists
//!
//! A template that names `Host.Invoke` must not name Tauri; the contract is the
//! host-neutral side and `Host_Provider` is the host-specific side. As rows, a
//! provider covers a contract or leaves a named hole, and a second host is a
//! second provider row rather than a second code path.
//!
//! ## What it refuses
//!
//! - A contract without an id, version or operation.
//! - A repeated operation, or a digest that does not match the row.

Family! {

	Host_Contract,

	Schema: "Land.Knowledge.HostContract/dev",

	Table: Host_Contract,

	Title: "HostContracts",

	Projection: "host_contracts",

	Keys: Summary,

	Fields {
		/// Stable contract id (`Host/Contract`).
		Id: String,

		/// The port names the contract requires.
		Operations: Vec<String>,

		/// The contract version.
		Version: String,

		/// SHA-256 over `Id|Version|Operations`.
		Digest: String,
	},

	Key: |Each: &Type| Each.Id.clone(),

	Defaults: Defaults_Decl(),

	Validate: |_Store: &std::path::Path, Each: &Type| {
		if Each.Id.is_empty() || Each.Version.is_empty() {
			return Err(String::from("a host contract needs an id and a version"));
		}

		if Each.Operations.is_empty() {
			return Err(format!(
				"host contract `{}` declares no operation",

				Each.Id
			));
		}

		let mut Seen:std::collections::BTreeSet<&str> =
			std::collections::BTreeSet::new();

		for Operation in &Each.Operations {
			if Operation.is_empty() {
				return Err(format!(
					"host contract `{}` has an empty operation",

					Each.Id
				));
			}

			if !Seen.insert(Operation.as_str()) {
				return Err(format!(
					"host contract `{}` repeats operation `{Operation}`",

					Each.Id
				));
			}
		}

		let Computed = Digest_For(Each);

		if Each.Digest != Computed {
			return Err(format!(
				"host contract `{}` digest `{}` != computed `{Computed}`",

				Each.Id, Each.Digest
			));
		}

		Ok(())
	},

	Message: "every host contract names its id, operations, version and digest",
}

/// SHA-256 over the contract's identity, version and sorted operations.
pub fn Digest_For(Each:&Type) -> String {
	let mut Operations = Each.Operations.clone();

	Operations.sort();

	crate::Model::Digest_Of(&format!(
		"{}|{}|{}",
		Each.Id,
		Each.Version,
		Operations.join(",")
	))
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
		Id:String::from("Host/Contract"),

		Operations,

		Version:String::from("1"),

		Digest:String::new(),
	};

	Row.Digest = Digest_For(&Row);

	vec![Row]
}
