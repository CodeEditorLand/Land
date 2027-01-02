//! # LibraryStore::Inventory::Mechanism::Defaults_Decl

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
			M::Mechanism::Get_Channel::Const,
			P::Plane::Renderer_Main::Const,
			C::Collector::Pending::Const,
			S::Status::Pending::Const,
			"getChannel(name) caller",
		),
		Row(
			M::Mechanism::Channel_Registration::Const,
			P::Plane::Renderer_Main::Const,
			C::Collector::Channels::Const,
			S::Status::Derived::Const,
			"channel-registration('id', handler)",
		),
		Row(
			M::Mechanism::Register_Main_Process_Remote_Service::Const,
			P::Plane::Renderer_Main::Const,
			C::Collector::Pending::Const,
			S::Status::Pending::Const,
			"main-process remote service declaration",
		),
		Row(
			M::Mechanism::Register_Shared_Process_Remote_Service::Const,
			P::Plane::Shared_Process::Const,
			C::Collector::Pending::Const,
			S::Status::Pending::Const,
			"shared-process remote service declaration",
		),
		Row(
			M::Mechanism::IPC_Renderer::Const,
			P::Plane::Renderer_Main::Const,
			C::Collector::Pending::Const,
			S::Status::Pending::Const,
			"ipcRenderer.invoke/send/on",
		),
		Row(
			M::Mechanism::Channel_Call::Const,
			P::Plane::Renderer_Main::Const,
			C::Collector::Pending::Const,
			S::Status::Pending::Const,
			"IChannel.call(command, arg)",
		),
		Row(
			M::Mechanism::Create_Proxy_Identifier::Const,
			P::Plane::Ext_Host_Main::Const,
			C::Collector::Proxies::Const,
			S::Status::Derived::Const,
			"createProxyIdentifier('MainThreadX')",
		),
		Row(
			M::Mechanism::Proxy_Method::Const,
			P::Plane::Proxy::Const,
			C::Collector::Proxies::Const,
			S::Status::Derived::Const,
			"proxy interface method joined from Proxy + Schema",
		),
		Row(
			M::Mechanism::Route::Const,
			P::Plane::Route::Const,
			C::Collector::Commands::Const,
			S::Status::Derived::Const,
			"route surface joined from Route + Command",
		),
		Row(
			M::Mechanism::Boundary::Const,
			P::Plane::Boundary::Const,
			C::Collector::Services::Const,
			S::Status::Derived::Const,
			"service boundary surface joined from Boundary + Service",
		),
		Row(
			M::Mechanism::Register_Command::Const,
			P::Plane::Service::Const,
			C::Collector::Commands::Const,
			S::Status::Derived::Const,
			"registerCommand('id', handler)",
		),
		Row(
			M::Mechanism::Register_Keybinding_Rule::Const,
			P::Plane::Service::Const,
			C::Collector::Keybindings::Const,
			S::Status::Derived::Const,
			"registerKeybindingRule({ id, key })",
		),
		Row(
			M::Mechanism::Append_Menu_Item::Const,
			P::Plane::Service::Const,
			C::Collector::Menus::Const,
			S::Status::Derived::Const,
			"appendMenuItem/appendMenuItems",
		),
		Row(
			M::Mechanism::Register_Extension_Point::Const,
			P::Plane::Service::Const,
			C::Collector::Extension_Points::Const,
			S::Status::Derived::Const,
			"registerExtensionPoint({ extensionPoint })",
		),
		Row(
			M::Mechanism::Service_Decorator::Const,
			P::Plane::Service::Const,
			C::Collector::Services::Const,
			S::Status::Derived::Const,
			"service-decorator<T>('id')",
		),
		Row(
			M::Mechanism::Contributes::Const,
			P::Plane::Contribution::Const,
			C::Collector::Pending::Const,
			S::Status::Pending::Const,
			"extension manifest contributes.*",
		),
		Row(
			M::Mechanism::Tauri_Command::Const,
			P::Plane::Tauri::Const,
			C::Collector::Pending::Const,
			S::Status::Pending::Const,
			"#[tauri::command] / invoke_handler!",
		),
		Row(
			M::Mechanism::VSCode_API::Const,
			P::Plane::Renderer_Ext_Host::Const,
			C::Collector::Pending::Const,
			S::Status::Pending::Const,
			"vscode.<namespace>.<member>",
		),
		Row(
			M::Mechanism::Sky_Channel::Const,
			P::Plane::Sky_Bridge::Const,
			C::Collector::Pending::Const,
			S::Status::Pending::Const,
			"sky:// channel name",
		),
		Row(
			M::Mechanism::Mountain_IPC_Invoke::Const,
			P::Plane::Tauri::Const,
			C::Collector::Pending::Const,
			S::Status::Pending::Const,
			"MountainIPCInvoke method literal/prefix",
		),
		Row(
			M::Mechanism::Host_Port::Const,
			P::Plane::Host::Const,
			C::Collector::Pending::Const,
			S::Status::Pending::Const,
			"Host.Contract port",
		),
	]
}

use super::*;