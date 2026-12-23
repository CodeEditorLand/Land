//! # LibraryStore::Host::Template: a host implementation as a reversible template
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
//! - The Tauri template's `Invoke` binding names the bridge-installed host seam
//!   (`globalThis.__LAND_HOST__?.Invoke`); the route's bridge provides either
//!   Tauri IPC or `Vine.RendererService`, so Rest's boot/IPC programs never
//!   hardcode `__TAURI_INTERNALS__`.

Family! {

	HostTemplate,

	Schema: "Land.Knowledge.HostTemplate/dev",

	Table: HostTemplate,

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

	Defaults: Defaults_Decl(),

	Validate: |_Store: &std::path::Path, Each: &Type| {
		Operational::Seal::Require(
			"a host template",

			&[
				("Id", &Each.ID),

				("Contract", &Each.Contract),

				("Host", &Each.Host),

				("Implementation", &Each.Implementation),

				("State", &Each.State),
			],
		)?;

		Operational::Seal::One_Of(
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

		Operational::Seal::Sealed(
			"host template",

			&Each.ID,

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

	Operational::Seal::Digest(&[
		&Each.ID,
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
	crate::Host::Provider::Binding_For(&Each.Bindings, Port)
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
		Bindings:Bindings.to_vec(),

		Contract:One.Contract.clone(),

		Digest:String::new(),

		Host:String::from(Host),

		ID:Id_Of(Host, &One.Contract),

		Implementation:String::from(Implementation),

		Ports:One.Ports.clone(),

		State:String::from("Overload"),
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
) -> Result<crate::Host::Substitution::Type, String> {
	if From.Contract != To.Contract {
		return Err(format!(
			"template `{}` contract `{}` != `{}` contract `{}`",
			To.ID, To.Contract, From.ID, From.Contract
		));
	}

	let Missing:Vec<&str> = From
		.Ports
		.iter()
		.filter(|Port| Binding_For(To, Port).is_none())
		.map(|Port| Port.as_str())
		.collect();

	S!(Guard(
		Missing.is_empty(),
		format!(
			"template `{}` does not bind ports: {}",
			To.ID,
			Missing.join(", ")
		)
	));

	let mut Out = crate::Host::Substitution::Type {
		Contract:From.Contract.clone(),

		Digest:String::new(),

		From:From.Host.clone(),

		ID:format!("{}~{}", From.ID, To.Host),

		State:String::from("Active"),

		To:To.Host.clone(),

		Verification:format!("ports:{}", From.Ports.join(",")),
	};

	Out.Digest = crate::Host::Substitution::Digest_For(&Out);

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
) -> crate::Host::Provider::Type {
	let mut Out = crate::Host::Provider::Type {
		Bindings:Template.Bindings.clone(),

		Contract:String::from(Contract),

		Digest:String::new(),

		ID:Template.Host.clone(),

		Owner:String::from(Owner),

		Requires:Requires.to_vec(),

		State:match Template.State.as_str() {
			"Active" => String::from("Active"),

			_ => String::from("Retired"),
		},

		Tokens:Tokens.to_vec(),
	};

	Out.Digest = crate::Host::Provider::Digest_For(&Out);

	Out
}

/// The stored templates: the active Tauri IPC template (whose `Invoke` port is
/// the bridge-installed host seam) and a Mock overload of the same ports.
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
			Bindings:vec![
				String::from(
					"Invoke=globalThis.__LAND_HOST__?.Invoke",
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

			Contract:String::from("IPC"),

			Digest:String::new(),

			Host:String::from("Tauri"),

			ID:Id_Of("Tauri", "IPC"),

			Implementation:String::from("Store::Host::Template::Defaults"),

			Ports:Ports.clone(),

			State:String::from("Active"),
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
		"Store::Host::Template::Mock",
	);

	vec![Tauri, Mock]
}
