//! # Store::Host_Provider: one host's binding of the host contract ports
//!
//! ## What this is
//!
//! `Host_Provider` rows: `{ Id, Contract, Bindings, Requires, Tokens, Owner,
//! State, Digest }` - one host implementation of a `Host_Contract`: each
//! binding is `Port=Expression` (for Tauri: `Invoke=globalThis.__TAURI__?.core?
//! .invoke ?? globalThis.__TAURI__?.invoke`), `Requires` names the crates or
//! plugins the provider needs, `Tokens` are the strings that must be absent
//! when the provider is not selected, and `State` is `Active`, `Retired` or
//! `Rollback`. The row is self-sealing.
//!
//! ## Why it exists
//!
//! Tauri is one host, not the shape of the code. As a provider row, the same
//! `Host.*` template compiles against another host by adding a second row;
//! retiring a provider keeps the row as evidence, so a host swap is a state
//! change (reversible) and an override is a separate row (overloadable).
//!
//! ## What it refuses
//!
//! - A provider without an id, contract, owner or binding.
//! - A binding that is not `Port=Expression`, or repeats a port.
//! - A state outside `Active`, `Retired`, `Rollback`.
//! - A contract outside the declared defaults and the store.
//! - A digest that does not match the row.

Family! {

	Host_Provider,

	Schema: "Land.Knowledge.HostProvider/dev",

	Table: Host_Provider,

	Title: "HostProviders",

	Projection: "host_providers",

	Keys: Summary,

	Fields {
		/// Stable provider id (the host name, `Tauri`).
		Id: String,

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

		/// SHA-256 over `Id|Contract|Bindings|Requires|Tokens|Owner|State`.
		Digest: String,
	},

	Key: |Each: &Type| Each.Id.clone(),

	Defaults: Defaults_Decl(),

	Validate: |Store: &std::path::Path, Each: &Type| {
		crate::Seal::Require(
			"a host provider",

			&[
				("Id", &Each.Id),

				("Contract", &Each.Contract),

				("Owner", &Each.Owner),
			],
		)?;

		crate::Seal::One_Of(
			"host provider",

			&Each.Id,

			"state",

			&Each.State,

			&["Active", "Retired", "Rollback"],
		)?;

		if Each.Bindings.is_empty() {
			return Err(format!(
				"host provider `{}` binds no port",

				Each.Id
			));
		}

		let mut Seen:std::collections::BTreeSet<String> =
			std::collections::BTreeSet::new();

		for Binding in &Each.Bindings {
			let Some((Port, Expr)) = Binding.split_once('=') else {
				return Err(format!(
					"host provider `{}` binding `{Binding}` is not Port=Expression",

					Each.Id
				));
			};

			if Port.trim().is_empty() || Expr.trim().is_empty() {
				return Err(format!(
					"host provider `{}` binding `{Binding}` needs a port and an expression",

					Each.Id
				));
			}

			if !Seen.insert(Port.trim().to_string()) {
				return Err(format!(
					"host provider `{}` repeats port `{Port}`",

					Each.Id
				));
			}
		}

		let Known = crate::HostContract::Defaults()
			.iter()
			.any(|One| One.Id == Each.Contract)

			|| crate::Seal::Known(Store, crate::Table::Host_Contract, &Each.Contract);

		if !Known {
			return Err(format!(
				"host provider `{}` names unknown contract `{}`",

				Each.Id, Each.Contract
			));
		}

		crate::Seal::Sealed(
			"host provider",

			&Each.Id,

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

	crate::Seal::Digest(&[
		&Each.Id,
		&Each.Contract,
		&Bindings,
		&Requires,
		&Tokens,
		&Each.Owner,
		&Each.State,
	])
}

/// Parse the provider's `Port=Expression` bindings into `(port, expression)`
/// pairs, sorted by port.
pub fn Bindings_Of(Each:&Type) -> Result<Vec<(String, String)>, String> {
	let mut Out:Vec<(String, String)> = Vec::new();

	for Binding in &Each.Bindings {
		let Some((Port, Expr)) = Binding.split_once('=') else {
			return Err(format!(
				"host provider `{}` binding `{Binding}` is not Port=Expression",
				Each.Id
			));
		};

		Out.push((Port.trim().to_string(), Expr.trim().to_string()));
	}

	Out.sort_by(|A, B| A.0.cmp(&B.0));

	Ok(Out)
}

/// The contract operations a provider does not bind: the named holes.
pub fn Missing_Ports(
	Contract:&crate::HostContract::Type,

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

	match Active.as_slice() {
		[One] => Ok(*One),

		[] => Err(format!("no active host provider for contract `{Contract}`")),

		Many => {
			let Ids:Vec<&str> =
				Many.iter().map(|Each| Each.Id.as_str()).collect();

			Err(format!(
				"contract `{Contract}` has {} active providers: {}",
				Many.len(),
				Ids.join(", ")
			))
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
		Provider.Id
	))
}

/// The Tauri provider: the bindings, requirements and tokens the current host
/// carries, recorded as a row so another host can be a second row.
fn Defaults_Decl() -> Vec<Type> {
	let mut Row = Type {
		Id:String::from("Tauri"),

		Contract:String::from("Host/Contract"),

		Bindings:vec![
			String::from(
				"Invoke=globalThis.__TAURI__?.core?.invoke ?? \
				 globalThis.__TAURI__?.invoke",
			),
			String::from("OpenWindow=globalThis.__TAURI__?.webviewWindow"),
			String::from("ReadFile=globalThis.__TAURI__?.fs?.readTextFile"),
			String::from("WriteFile=globalThis.__TAURI__?.fs?.writeTextFile"),
			String::from("ShowDialog=globalThis.__TAURI__?.dialog?.open"),
			String::from(
				"Clipboard=globalThis.__TAURI__?.clipboardManager?.writeText",
			),
			String::from("Emit=globalThis.__TAURI__?.event?.emit"),
			String::from("Listen=globalThis.__TAURI__?.event?.listen"),
			String::from("Path=globalThis.__TAURI__?.path"),
			String::from("Env=globalThis.__TAURI__?.env"),
			String::from("Exit=globalThis.__TAURI__?.process?.exit"),
		],

		Requires:vec![
			String::from("tauri"),
			String::from("wry"),
			String::from("tauri-plugin-dialog"),
			String::from("tauri-plugin-fs"),
			String::from("tauri-plugin-localhost"),
		],

		Tokens:vec![
			String::from("__TAURI__"),
			String::from("MountainIPCInvoke"),
			String::from("@tauri-apps/api"),
			String::from("tauri"),
			String::from("wry"),
		],

		Owner:String::from("Mountain"),

		State:String::from("Active"),

		Digest:String::new(),
	};

	Row.Digest = Digest_For(&Row);

	vec![Row]
}
