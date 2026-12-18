//! # Store::Mechanism: one surface mechanism the inventory enumerates
//!
//! ## What this is
//!
//! `Mechanism` rows: `{ Id, Plane, Collector, Status, Evidence, Derivation }` -
//! one record per way a surface can exist (an IPC call, a channel
//! registration, a manifest contribution, a host port). The mechanism list is
//! the finite universe the inventory closes over; instances are `Surface` rows.
//!
//! ## Why it exists
//!
//! A surface cannot be called complete while the ways it can exist are an
//! unwritten list. As rows, every mechanism names its plane, the collector that
//! reads it, and whether it is `Derived`, `Pending` or `Excluded`; the census
//! counts instances per mechanism and a mechanism without a collector is a
//! named hole.
//!
//! ## What it refuses
//!
//! - A mechanism without an id, plane, collector or status.
//! - A plane outside the declared `Planes` list.
//! - A status outside `Derived`, `Pending`, `Excluded`.

Family! {

	Mechanism,

	Schema: "Land.Knowledge.Mechanism/dev",

	Table: Mechanism,

	Title: "Mechanisms",

	Projection: "mechanisms",

	Key_Mode: Summary,

	Field {
		/// Stable mechanism id (`getChannel`, `channel-registration`, ...).
		Id: String,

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

	Key: |Each: &Type| Each.Id.clone(),

	Defaults: Defaults_Decl(),

	Validate: |_Store: &std::path::Path, Each: &Type| {
		crate::Seal::Require(
			"a mechanism",

			&[
				("Id", &Each.Id),

				("Plane", &Each.Plane),

				("Collector", &Each.Collector),

				("Status", &Each.Status),
			],
		)?;

		crate::Seal::One_Of(
			"mechanism",

			&Each.Id,

			"plane",

			&Each.Plane,

			Planes,
		)?;

		crate::Seal::One_Of(
			"mechanism",

			&Each.Id,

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
		|Id:&str, Plane:&str, Collector:&str, Status:&str, Evidence:&str| {
			Type {
				Id:String::from(Id),

				Plane:String::from(Plane),

				Collector:String::from(Collector),

				Status:String::from(Status),

				Evidence:String::from(Evidence),

				Derivation:String::from("Store::Mechanism::Defaults"),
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
