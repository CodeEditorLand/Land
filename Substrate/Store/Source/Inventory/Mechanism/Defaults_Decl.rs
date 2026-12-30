//! # LibraryStore::Inventory::Mechanism::Defaults_Decl

/// The mechanisms the inventory enumerates: the finite universe a surface can
/// come from, with the collector that reads it or `Pending` until one exists.
pub(super) fn Fn() -> Vec<Type> {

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

	use crate::Foundation::Vocabulary::{
		Collector as C,
		Mechanism as M,
		Plane as P,
		Status as S,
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

use super::*;
