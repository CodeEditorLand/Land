//! # LibraryStore::Mechanism: one surface mechanism the inventory enumerates
//!
//! ## Contract
//!
//! - `Mechanism` rows `{ ID, Plane, Collector, Status, Evidence, Derivation }`
//!   MUST record one way a surface can exist; `Status` is `Derived`, `Pending`
//!   or `Excluded`.
//! - A mechanism without id, plane, collector or status, a plane outside
//!   `Planes`, or an unknown status MUST be refused.
//!
//! ## Limits
//!
//! - Mechanisms are the finite universe; instances are `Surface` rows.
//! - A mechanism without a collector is a named hole, not silently complete.

Family! {

	Mechanism,

	Schema: "Land.Knowledge.Mechanism/dev",

	Table: Mechanism,

	Title: "Mechanisms",

	Projection: "mechanisms",

	Key_Mode: Summary,

	Field {
		/// Stable mechanism id (`getChannel`, `channel-registration`, ...).
		ID: String,

		/// The plane the mechanism belongs to (`RendererMain`, ...).
		Plane: String,

		/// The collector that reads it (`Channels`, `Pending`, ...).
		Collector: String,

		/// `Derived` | `Pending` | `Excluded`.
		Status: String,

		/// Why it is excluded or what the collector reads.
		Evidence: String,

		/// What produced this record.
		Derivation: String,
	},

	Key: |Each: &Type| Each.ID.clone(),

	Defaults: Defaults_Decl(),

	Validate: |_Store: &std::path::Path, Each: &Type| {
		Operational::Seal::Require(
			"a mechanism",

			&[
				("Id", &Each.ID),

				("Plane", &Each.Plane),

				("Collector", &Each.Collector),

				("Status", &Each.Status),
			],
		)?;

		Operational::Seal::One_Of(
			"mechanism",

			&Each.ID,

			"plane",

			&Each.Plane,

			Planes,
		)?;

		Operational::Seal::One_Of(
			"mechanism",

			&Each.ID,

			"status",

			&Each.Status,

			&[
				crate::Vocabulary::Status::Derived,

				crate::Vocabulary::Status::Pending,

				crate::Vocabulary::Status::Excluded,
			],
		)?;

		Ok(())
	},

	Message: "every mechanism names its id, plane, collector, status and evidence",
}

/// The planes a mechanism can belong to.
pub const Planes:&[&str] = &[
	crate::Vocabulary::Plane::Renderer_Main,

	crate::Vocabulary::Plane::Renderer_Ext_Host,

	crate::Vocabulary::Plane::Ext_Host_Main,

	crate::Vocabulary::Plane::Shared_Process,

	crate::Vocabulary::Plane::Sky_Bridge,

	crate::Vocabulary::Plane::Tauri,

	crate::Vocabulary::Plane::Contribution,

	crate::Vocabulary::Plane::Service,

	crate::Vocabulary::Plane::Host,

	crate::Vocabulary::Plane::Artifact,

	crate::Vocabulary::Plane::Proxy,

	crate::Vocabulary::Plane::Route,

	crate::Vocabulary::Plane::Boundary,
];

/// The mechanisms the inventory enumerates: the finite universe a surface can
/// come from, with the collector that reads it or `Pending` until one exists.
fn Defaults_Decl() -> Vec<Type> {

	use crate::Vocabulary::{
		Collector as C,
		Mechanism as M,
		Plane as P,
		Status as S,
	};

	let Row =
		|ID:&str, Plane:&str, Collector:&str, Status:&str, Evidence:&str| {
			Type {
				Collector:String::from(Collector),

				Derivation:String::from("Store::Mechanism::Defaults"),

				Evidence:String::from(Evidence),

				ID:String::from(ID),

				Plane:String::from(Plane),

				Status:String::from(Status),
			}
		};

	vec![
		Row(
			M::Get_Channel,

			P::Renderer_Main,

			C::Pending,

			S::Pending,

			"getChannel(name) caller",
		),

		Row(
			M::Channel_Registration,

			P::Renderer_Main,

			C::Channels,

			S::Derived,

			"channel-registration('id', handler)",
		),

		Row(
			M::Register_Main_Process_Remote_Service,

			P::Renderer_Main,

			C::Pending,

			S::Pending,

			"main-process remote service declaration",
		),

		Row(
			M::Register_Shared_Process_Remote_Service,

			P::Shared_Process,

			C::Pending,

			S::Pending,

			"shared-process remote service declaration",
		),

		Row(
			M::IPC_Renderer,

			P::Renderer_Main,

			C::Pending,

			S::Pending,

			"ipcRenderer.invoke/send/on",
		),

		Row(
			M::Channel_Call,

			P::Renderer_Main,

			C::Pending,

			S::Pending,

			"IChannel.call(command, arg)",
		),

		Row(
			M::Create_Proxy_Identifier,

			P::Ext_Host_Main,

			C::Proxies,

			S::Derived,

			"createProxyIdentifier('MainThreadX')",
		),

		Row(
			M::Proxy_Method,

			P::Proxy,

			C::Proxies,

			S::Derived,

			"proxy interface method joined from Proxy + Schema",
		),

		Row(
			M::Route,

			P::Route,

			C::Commands,

			S::Derived,

			"route surface joined from Route + Command",
		),

		Row(
			M::Boundary,

			P::Boundary,

			C::Services,

			S::Derived,

			"service boundary surface joined from Boundary + Service",
		),

		Row(
			M::Register_Command,

			P::Service,

			C::Commands,

			S::Derived,

			"registerCommand('id', handler)",
		),

		Row(
			M::Register_Keybinding_Rule,

			P::Service,

			C::Keybindings,

			S::Derived,

			"registerKeybindingRule({ id, key })",
		),

		Row(
			M::Append_Menu_Item,

			P::Service,

			C::Menus,

			S::Derived,

			"appendMenuItem/appendMenuItems",
		),

		Row(
			M::Register_Extension_Point,

			P::Service,

			C::Extension_Points,

			S::Derived,

			"registerExtensionPoint({ extensionPoint })",
		),

		Row(
			M::Service_Decorator,

			P::Service,

			C::Services,

			S::Derived,

			"service-decorator<T>('id')",
		),

		Row(
			M::Contributes,

			P::Contribution,

			C::Pending,

			S::Pending,

			"extension manifest contributes.*",
		),

		Row(
			M::Tauri_Command,

			P::Tauri,

			C::Pending,

			S::Pending,

			"#[tauri::command] / invoke_handler!",
		),

		Row(
			M::VSCode_API,

			P::Renderer_Ext_Host,

			C::Pending,

			S::Pending,

			"vscode.<namespace>.<member>",
		),

		Row(
			M::Sky_Channel,

			P::Sky_Bridge,

			C::Pending,

			S::Pending,

			"sky:// channel name",
		),

		Row(
			M::Mountain_IPC_Invoke,

			P::Tauri,

			C::Pending,

			S::Pending,

			"MountainIPCInvoke method literal/prefix",
		),

		Row(
			M::Host_Port,

			P::Host,

			C::Pending,

			S::Pending,

			"Host.Contract port",
		),
	]
}
