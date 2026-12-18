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

	Keys: Summary,

	Fields {
		/// Stable mechanism id (`getChannel`, `registerChannel`, ...).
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
		for (Field, Value) in [
			("Id", &Each.Id),

			("Plane", &Each.Plane),

			("Collector", &Each.Collector),

			("Status", &Each.Status),
		] {
			if Value.is_empty() {
				return Err(format!("a mechanism needs a {Field}"));
			}
		}

		if !Planes.contains(&Each.Plane.as_str()) {
			return Err(format!(
				"mechanism `{}` has unknown plane `{}`",

				Each.Id, Each.Plane
			));
		}

		if !matches!(Each.Status.as_str(), "Derived" | "Pending" | "Excluded") {
			return Err(format!(
				"mechanism `{}` has unknown status `{}`",

				Each.Id, Each.Status
			));
		}

		Ok(())
	},

	Message: "every mechanism names its id, plane, collector, status and evidence",
}

/// The planes a mechanism can belong to.
pub const Planes:&[&str] = &[
	"RendererMain",
	"RendererExtHost",
	"ExtHostMain",
	"SharedProcess",
	"SkyBridge",
	"Tauri",
	"Contribution",
	"Service",
	"Host",
	"Artifact",
];

/// The mechanisms the inventory enumerates: the finite universe a surface can
/// come from, with the collector that reads it or `Pending` until one exists.
fn Defaults_Decl() -> Vec<Type> {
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
			"getChannel",
			"RendererMain",
			"Pending",
			"Pending",
			"getChannel(name) caller",
		),
		Row(
			"registerChannel",
			"RendererMain",
			"Channels",
			"Derived",
			"registerChannel('id', handler)",
		),
		Row(
			"registerMainProcessRemoteService",
			"RendererMain",
			"Pending",
			"Pending",
			"main-process remote service declaration",
		),
		Row(
			"registerSharedProcessRemoteService",
			"SharedProcess",
			"Pending",
			"Pending",
			"shared-process remote service declaration",
		),
		Row(
			"ipcRenderer",
			"RendererMain",
			"Pending",
			"Pending",
			"ipcRenderer.invoke/send/on",
		),
		Row(
			"channel-call",
			"RendererMain",
			"Pending",
			"Pending",
			"IChannel.call(command, arg)",
		),
		Row(
			"createProxyIdentifier",
			"ExtHostMain",
			"Proxies",
			"Derived",
			"createProxyIdentifier('MainThreadX')",
		),
		Row(
			"registerCommand",
			"Service",
			"Commands",
			"Derived",
			"registerCommand('id', handler)",
		),
		Row(
			"registerKeybindingRule",
			"Service",
			"Keybindings",
			"Derived",
			"registerKeybindingRule({ id, key })",
		),
		Row(
			"appendMenuItem",
			"Service",
			"Menus",
			"Derived",
			"appendMenuItem/appendMenuItems",
		),
		Row(
			"registerExtensionPoint",
			"Service",
			"ExtensionPoints",
			"Derived",
			"registerExtensionPoint({ extensionPoint })",
		),
		Row(
			"createDecorator",
			"Service",
			"Services",
			"Derived",
			"createDecorator<T>('id')",
		),
		Row(
			"contributes",
			"Contribution",
			"Pending",
			"Pending",
			"extension manifest contributes.*",
		),
		Row(
			"tauri-command",
			"Tauri",
			"Pending",
			"Pending",
			"#[tauri::command] / invoke_handler!",
		),
		Row(
			"vscode-api",
			"RendererExtHost",
			"Pending",
			"Pending",
			"vscode.<namespace>.<member>",
		),
		Row(
			"sky-channel",
			"SkyBridge",
			"Pending",
			"Pending",
			"sky:// channel name",
		),
		Row(
			"mountain-ipc-invoke",
			"Tauri",
			"Pending",
			"Pending",
			"MountainIPCInvoke method literal/prefix",
		),
		Row("host-port", "Host", "Pending", "Pending", "Host.Contract port"),
	]
}
