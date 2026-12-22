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

	Table: Host_Provider,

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

	Defaults: Defaults_Decl(),

	Validate: |Store: &std::path::Path, Each: &Type| {
		Operational::Seal::Require(
			"a host provider",

			&[
				("Id", &Each.ID),

				("Contract", &Each.Contract),

				("Owner", &Each.Owner),
			],
		)?;

		Operational::Seal::One_Of(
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

		let Known = crate::Host::Contract::Defaults()
			.iter()
			.any(|One| One.ID == Each.Contract)

			|| crate::Seal::Known(Store, Tabular::Table::Host_Contract, &Each.Contract);

		S!(Guard(
			Known,

			format!(
				"host provider `{}` names unknown contract `{}`",

				Each.ID, Each.Contract
			)
		));

		Operational::Seal::Sealed(
			"host provider",

			&Each.ID,

			&Each.Digest,

			&Digest_For(Each),
		)?;

		Ok(())
	},

	Message: "every host provider names its id, contract, bindings, requires, tokens, owner, state and digest",
}

/// SHA-256 over the provider's identity, bindings, requirements and state.
pub fn Digest_For(Each:&Type) -> String {

	let mut Bindings = Each.Bindings.clone();

	Bindings.sort();

	let mut Requires = Each.Requires.clone();

	Requires.sort();

	let mut Tokens = Each.Tokens.clone();

	Tokens.sort();

	let Bindings = Bindings.join(";");

	let Requires = Requires.join(",");

	let Tokens = Tokens.join(",");

	Operational::Seal::Digest(&[
		&Each.ID,

		&Each.Contract,

		&Bindings,

		&Requires,

		&Tokens,

		&Each.Owner,

		&Each.State,
	])
}

/// The binding expression for one port in a `Port=Expression` list.
pub fn Binding_For<'a>(Bindings:&'a [String], Port:&str) -> Option<&'a str> {

	let Prefix = format!("{Port}=");

	Bindings.iter().find_map(|Binding| Binding.strip_prefix(&Prefix))
}

/// Parse the provider's `Port=Expression` bindings into `(port, expression)`
/// pairs, sorted by port.
pub fn Bindings_Of(Each:&Type) -> Result<Vec<(String, String)>, String> {

	let mut Out:Vec<(String, String)> = Vec::new();

	for Binding in &Each.Bindings {
		let Some((Port, Expr)) = Binding.split_once('=') else {
			return Err(format!(
				"host provider `{}` binding `{Binding}` is not Port=Expression",

				Each.ID
			));
		};

		Out.push((Port.trim().to_string(), Expr.trim().to_string()));
	}

	Out.sort_by(|A, B| A.0.cmp(&B.0));

	Ok(Out)
}

/// The contract operations a provider does not bind: the named holes.
pub fn Missing_Ports(
	Contract:&crate::Host::Contract::Type,

	Provider:&Type,
) -> Result<Vec<String>, String> {

	let Bound = Bindings_Of(Provider)?;

	let mut Out:Vec<String> = Vec::new();

	for Operation in &Contract.Operations {
		if !Bound.iter().any(|(Port, _)| Port == Operation) {
			Out.push(Operation.clone());
		}
	}

	Out.sort();

	Ok(Out)
}

/// The one active provider for a contract, or a refusal naming the absence or
/// the ambiguity.
pub fn Active<'a>(
	Contract:&str,

	Providers:&'a [Type],
) -> Result<&'a Type, String> {

	let Active:Vec<&Type> = Providers
		.iter()
		.filter(|Each| Each.Contract == Contract && Each.State == "Active")
		.collect();

	match ::Kernel::Identity::Unique(
		&Active,

		|Each| Each.ID.as_str(),

		&format!("contract `{Contract}`"),

		"active providers",
	)? {
		Some(One) => Ok(*One),

		None => {
			Err(format!("no active host provider for contract `{Contract}`"))
		},
	}
}

/// Resolve one port against the active providers of a contract: exactly one
/// active provider binds it, or the call refuses by name.
pub fn Resolve(
	Contract:&str,

	Port:&str,

	Providers:&[Type],
) -> Result<String, String> {

	Binding(Active(Contract, Providers)?, Port)
}

/// The binding of one port on one provider, or a refusal naming the provider
/// and the port.
pub fn Binding(Provider:&Type, Port:&str) -> Result<String, String> {

	for (Name, Expr) in Bindings_Of(Provider)? {
		if Name == Port {
			return Ok(Expr);
		}
	}

	Err(format!(
		"host provider `{}` has no binding for port `{Port}`",

		Provider.ID
	))
}

/// The Tauri provider derived from the active `HostTemplate`: the template
/// owns the host id and bindings; the provider adds the requires, tokens and
/// owner the current host carries.
fn Defaults_Decl() -> Vec<Type> {

	let Template = crate::Host::Template::Defaults().remove(0);

	let Requires = vec![
		String::from("tauri"),

		String::from("wry"),

		String::from("tauri-plugin-dialog"),

		String::from("tauri-plugin-fs"),

		String::from("tauri-plugin-localhost"),
	];

	let Tokens = vec![
		String::from("__TAURI__"),

		String::from("MountainIPCInvoke"),

		String::from("@tauri-apps/api"),

		String::from("tauri"),

		String::from("wry"),
	];

	vec![crate::Host::Template::Provider_For(
		&Template,

		"Host/Contract",

		&Requires,

		&Tokens,

		"Mountain",
	)]
}
