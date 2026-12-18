//! # Store::HostTemplate: a host implementation as a reversible template
//!
//! ## What this is
//!
//! `HostTemplate` rows: `{ Id, Contract, Host, Ports, Bindings, Implementation,
//! State, Digest }` - one host's implementation of a contract as a template:
//! the ports it serves, the binding expression per port (`Port=Binding`), the
//! implementing module/symbol and whether the template is `Active`,
//! `Retired` or an `Overload`. The row is self-sealing.
//!
//! ## Why it exists
//!
//! The Tauri implementation was spread across `HostProvider::Defaults`, the
//! boot program's `__TAURI__` probes and the shim. As a template row, the
//! implementation is data: `Overload` derives another host's template from
//! the same ports, `Binding_For` resolves one port, and `HostSubstitution`
//! swaps hosts reversibly with a rollback row.
//!
//! ## What it refuses
//!
//! - A template without an id, contract, host, implementation or state.
//! - A state outside `Active`, `Retired`, `Overload`.
//! - A binding that is not `Port=Binding`.
//! - A digest that does not match the row.

Family! {

	HostTemplate,

	Schema: "Land.Knowledge.HostTemplate/dev",

	Table: HostTemplate,

	Title: "HostTemplates",

	Projection: "host_templates",

	Keys: Summary,

	Fields {
		/// Canonical key `HostTemplate/<Host>/<Contract>`.
		Id: String,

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

	Key: |Each: &Type| Each.Id.clone(),

	Defaults: Defaults_Decl(),

	Validate: |_Store: &std::path::Path, Each: &Type| {
		crate::Seal::Require(
			"a host template",

			&[
				("Id", &Each.Id),

				("Contract", &Each.Contract),

				("Host", &Each.Host),

				("Implementation", &Each.Implementation),

				("State", &Each.State),
			],
		)?;

		crate::Seal::One_Of(
			"host template",

			&Each.Id,

			"state",

			&Each.State,

			&["Active", "Retired", "Overload"],
		)?;

		for Binding in &Each.Bindings {
			if !Binding.contains('=') {
				return Err(format!(
					"host template `{}` binding `{Binding}` is not Port=Binding",

					Each.Id
				));
			}
		}

		crate::Seal::Sealed(
			"host template",

			&Each.Id,

			&Each.Digest,

			&Digest_For(Each),
		)?;

		Ok(())
	},

	Message: "every host template names its id, contract, host, ports, bindings, implementation, state and digest",
}

/// The canonical id of one host template: `HostTemplate/<Host>/<Contract>`.
pub fn Id_Of(Host:&str, Contract:&str) -> String {
	format!("HostTemplate/{Host}/{Contract}")
}

/// SHA-256 over the template's identity, contract, host, ports, bindings,
/// implementation and state.
pub fn Digest_For(Each:&Type) -> String {
	let mut Bindings = Each.Bindings.clone();

	Bindings.sort();

	let Bindings = Bindings.join(";");

	crate::Seal::Digest(&[
		&Each.Id,
		&Each.Contract,
		&Each.Host,
		&Each.Ports.join(","),
		&Bindings,
		&Each.Implementation,
		&Each.State,
	])
}

/// The binding expression for one port, or `None` when the template has no
/// binding for it.
pub fn Binding_For<'a>(Each:&'a Type, Port:&str) -> Option<&'a str> {
	let Prefix = format!("{Port}=");

	Each.Bindings.iter().find_map(|Binding| Binding.strip_prefix(&Prefix))
}

/// Derive another host's template from one template's ports: the new host
/// keeps the port list, takes the given bindings and implementation, and is
/// marked `Overload` until admitted.
pub fn Overload(
	One:&Type,

	Host:&str,

	Bindings:&[String],

	Implementation:&str,
) -> Type {
	let mut Out = Type {
		Id:Id_Of(Host, &One.Contract),

		Contract:One.Contract.clone(),

		Host:String::from(Host),

		Ports:One.Ports.clone(),

		Bindings:Bindings.to_vec(),

		Implementation:String::from(Implementation),

		State:String::from("Overload"),

		Digest:String::new(),
	};

	Out.Digest = Digest_For(&Out);

	Out
}

/// Derive a `HostSubstitution` row from two host templates of the same
/// contract: the swap is admitted only when the target binds every port the
/// source declares; the verification names the shared ports.
pub fn Substitute(
	From:&Type,

	To:&Type,
) -> Result<crate::HostSubstitution::Type, String> {
	if From.Contract != To.Contract {
		return Err(format!(
			"template `{}` contract `{}` != `{}` contract `{}`",
			To.Id, To.Contract, From.Id, From.Contract
		));
	}

	let Missing:Vec<&str> = From
		.Ports
		.iter()
		.filter(|Port| Binding_For(To, Port).is_none())
		.map(|Port| Port.as_str())
		.collect();

	if !Missing.is_empty() {
		return Err(format!(
			"template `{}` does not bind ports: {}",
			To.Id,
			Missing.join(", ")
		));
	}

	let mut Out = crate::HostSubstitution::Type {
		Id:format!("{}~{}", From.Id, To.Host),

		Contract:From.Contract.clone(),

		From:From.Host.clone(),

		To:To.Host.clone(),

		State:String::from("Active"),

		Verification:format!("ports:{}", From.Ports.join(",")),

		Digest:String::new(),
	};

	Out.Digest = crate::HostSubstitution::Digest_For(&Out);

	Ok(Out)
}

/// Derive a `HostProvider` row from a host template: same host id, contract,
/// bindings and state, with the caller's requires, tokens and owner.
pub fn Provider_For(
	Template:&Type,

	Contract:&str,

	Requires:&[String],

	Tokens:&[String],

	Owner:&str,
) -> crate::HostProvider::Type {
	let mut Out = crate::HostProvider::Type {
		Id:Template.Host.clone(),

		Contract:String::from(Contract),

		Bindings:Template.Bindings.clone(),

		Requires:Requires.to_vec(),

		Tokens:Tokens.to_vec(),

		Owner:String::from(Owner),

		State:match Template.State.as_str() {
			"Active" => String::from("Active"),

			_ => String::from("Retired"),
		},

		Digest:String::new(),
	};

	Out.Digest = crate::HostProvider::Digest_For(&Out);

	Out
}

/// The stored templates: the active Tauri IPC template and a Mock overload of
/// the same ports.
fn Defaults_Decl() -> Vec<Type> {
	let Ports = vec![
		String::from("Invoke"),
		String::from("OpenWindow"),
		String::from("ReadFile"),
		String::from("WriteFile"),
		String::from("ShowDialog"),
		String::from("Clipboard"),
		String::from("Emit"),
		String::from("Listen"),
		String::from("Path"),
		String::from("Env"),
		String::from("Exit"),
	];

	let Tauri = {
		let mut Each = Type {
			Id:Id_Of("Tauri", "IPC"),

			Contract:String::from("IPC"),

			Host:String::from("Tauri"),

			Ports:Ports.clone(),

			Bindings:vec![
				String::from(
					"Invoke=globalThis.__TAURI_INTERNALS__?.invoke ?? \
					 globalThis.__TAURI__?.core?.invoke ?? \
					 globalThis.__TAURI__?.invoke",
				),
				String::from("OpenWindow=globalThis.__TAURI__?.webviewWindow"),
				String::from("ReadFile=globalThis.__TAURI__?.fs?.readTextFile"),
				String::from(
					"WriteFile=globalThis.__TAURI__?.fs?.writeTextFile",
				),
				String::from("ShowDialog=globalThis.__TAURI__?.dialog?.open"),
				String::from(
					"Clipboard=globalThis.__TAURI__?.clipboardManager?.\
					 writeText",
				),
				String::from("Emit=globalThis.__TAURI__?.event?.emit"),
				String::from("Listen=globalThis.__TAURI__?.event?.listen"),
				String::from("Path=globalThis.__TAURI__?.path"),
				String::from("Env=globalThis.__TAURI__?.env"),
				String::from("Exit=globalThis.__TAURI__?.process?.exit"),
			],

			Implementation:String::from("Store::HostTemplate::Defaults"),

			State:String::from("Active"),

			Digest:String::new(),
		};

		Each.Digest = Digest_For(&Each);

		Each
	};

	let Mock = Overload(
		&Tauri,
		"Mock",
		&[
			String::from("Invoke=globalThis.__LandMockInvoke__"),
			String::from("OpenWindow=globalThis.__LandMockOpenWindow__"),
			String::from("ReadFile=globalThis.__LandMockReadFile__"),
			String::from("WriteFile=globalThis.__LandMockWriteFile__"),
			String::from("ShowDialog=globalThis.__LandMockShowDialog__"),
			String::from("Clipboard=globalThis.__LandMockClipboard__"),
			String::from("Emit=globalThis.__LandMockEmit__"),
			String::from("Listen=globalThis.__LandMockListen__"),
			String::from("Path=globalThis.__LandMockPath__"),
			String::from("Env=globalThis.__LandMockEnv__"),
			String::from("Exit=globalThis.__LandMockExit__"),
		],
		"Store::HostTemplate::Mock",
	);

	vec![Tauri, Mock]
}
