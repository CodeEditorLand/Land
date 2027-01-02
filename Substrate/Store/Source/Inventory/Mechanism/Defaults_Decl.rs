//! # LibraryStore::Inventory::Mechanism::Defaults_Decl: the mechanisms the inventory enumerates: the finite universe a surface can come from, with the collector that reads it or `Pending` until one exists

/// The mechanisms the inventory enumerates: the finite universe a surface can
/// come from, with the collector that reads it or `Pending` until one exists.
pub(super) fn Fn() -> Vec<Type> {
	let Row = |ID: &str,

	           Plane: &str,

	           Collector: &str,

	           Status: &str,

	           Evidence: &str| {
		Type {
			Collector: String::from(Collector),

			Derivation: String::from("Store::Mechanism::Defaults"),

			Evidence: String::from(Evidence),

			ID: String::from(ID),

			Plane: String::from(Plane),

			Status: String::from(Status),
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
			M::Get_Channel::Const,
			P::Renderer_Main::Const,
			C::Pending::Const,
			S::Pending::Const,
			"getChannel(name) caller",
		),
		Row(
			M::Channel_Registration::Const,
			P::Renderer_Main::Const,
			C::Channels::Const,
			S::Derived::Const,
			"channel-registration('id', handler)",
		),
		Row(
			M::Register_Main_Process_Remote_Service::Const,
			P::Renderer_Main::Const,
			C::Pending::Const,
			S::Pending::Const,
			"main-process remote service declaration",
		),
		Row(
			M::Register_Shared_Process_Remote_Service::Const,
			P::Shared_Process::Const,
			C::Pending::Const,
			S::Pending::Const,
			"shared-process remote service declaration",
		),
		Row(
			M::IPC_Renderer::Const,
			P::Renderer_Main::Const,
			C::Pending::Const,
			S::Pending::Const,
			"ipcRenderer.invoke/send/on",
		),
		Row(
			M::Channel_Call::Const,
			P::Renderer_Main::Const,
			C::Pending::Const,
			S::Pending::Const,
			"IChannel.call(command, arg)",
		),
		Row(
			M::Create_Proxy_Identifier::Const,
			P::Ext_Host_Main::Const,
			C::Proxies::Const,
			S::Derived::Const,
			"createProxyIdentifier('MainThreadX')",
		),
		Row(
			M::Proxy_Method::Const,
			P::Proxy::Const,
			C::Proxies::Const,
			S::Derived::Const,
			"proxy interface method joined from Proxy + Schema",
		),
		Row(
			M::Route::Const,
			P::Route::Const,
			C::Commands::Const,
			S::Derived::Const,
			"route surface joined from Route + Command",
		),
		Row(
			M::Boundary::Const,
			P::Boundary::Const,
			C::Services::Const,
			S::Derived::Const,
			"service boundary surface joined from Boundary + Service",
		),
		Row(
			M::Register_Command::Const,
			P::Service::Const,
			C::Commands::Const,
			S::Derived::Const,
			"registerCommand('id', handler)",
		),
		Row(
			M::Register_Keybinding_Rule::Const,
			P::Service::Const,
			C::Keybindings::Const,
			S::Derived::Const,
			"registerKeybindingRule({ id, key })",
		),
		Row(
			M::Append_Menu_Item::Const,
			P::Service::Const,
			C::Menus::Const,
			S::Derived::Const,
			"appendMenuItem/appendMenuItems",
		),
		Row(
			M::Register_Extension_Point::Const,
			P::Service::Const,
			C::Extension_Points::Const,
			S::Derived::Const,
			"registerExtensionPoint({ extensionPoint })",
		),
		Row(
			M::Service_Decorator::Const,
			P::Service::Const,
			C::Services::Const,
			S::Derived::Const,
			"service-decorator<T>('id')",
		),
		Row(
			M::Contributes::Const,
			P::Contribution::Const,
			C::Pending::Const,
			S::Pending::Const,
			"extension manifest contributes.*",
		),
		Row(
			M::Tauri_Command::Const,
			P::Tauri::Const,
			C::Pending::Const,
			S::Pending::Const,
			"#[tauri::command] / invoke_handler!",
		),
		Row(
			M::VSCode_API::Const,
			P::Renderer_Ext_Host::Const,
			C::Pending::Const,
			S::Pending::Const,
			"vscode.<namespace>.<member>",
		),
		Row(
			M::Sky_Channel::Const,
			P::Sky_Bridge::Const,
			C::Pending::Const,
			S::Pending::Const,
			"sky:// channel name",
		),
		Row(
			M::Mountain_IPC_Invoke::Const,
			P::Tauri::Const,
			C::Pending::Const,
			S::Pending::Const,
			"MountainIPCInvoke method literal/prefix",
		),
		Row(
			M::Host_Port::Const,
			P::Host::Const,
			C::Pending::Const,
			S::Pending::Const,
			"Host.Contract port",
		),
	]
}

use super::*;
