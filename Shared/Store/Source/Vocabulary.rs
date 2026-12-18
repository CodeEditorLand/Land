//! # Store::Vocabulary: the identifiers and markers the products share
//!
//! ## What this is
//!
//! One barrel for the string identifiers that cross product boundaries: the
//! mechanism ids and planes the surface inventory closes over, the markers the
//! Rest programs leave in rewritten modules, the `MountainIPCInvoke` method
//! names the shell calls, and the `performance.mark` names the boot programs
//! emit. Each constant says what the string names and which products use it.
//!
//! ## Why it exists
//!
//! A string that names the same thing in two products is a contract written as
//! a literal: `"channel-registration"` in the inventory, a marker in a rewrite,
//! an IPC method in the shell, a mark name in a diagnostics reader. Collected
//! here, a rename is one edit, a reader sees the whole vocabulary in one place,
//! and a comment states who depends on each name.
//!
//! ## What it refuses
//!
//! - A value with no owner comment: every constant names its products.
//! - A second spelling: one constant per identifier; modules reference the
//!   constant instead of repeating the literal.
//! - A literal in the TypeScript programs that disagrees with these constants:
//!   the programs are authored against these names (their `// @ts-nocheck`
//!   headers carry the same spelling); a drift is a rename in both places.
//!
//! ## Who reads this barrel
//!
//! - `Store`: `Mechanism` rows and `Surface` ids use `Mechanism`/`Plane`.
//! - `Rest`: `Rewrite::Programs`, `Rewrite::Loader`, `Rewrite::Worker` and
//!   `Rewrite::OutputFolder` use `Marker`; the TS programs under
//!   `Configuration/Source/Rewrite/Programs` author the same mark and method
//!   names.
//! - `Mountain`: the IPC dispatcher and diagnostics read `IPC` method names.
//! - `Maintain`: inventory projections key on `Mechanism` ids.

/// The mechanism ids the surface inventory enumerates.
///
/// Used by: Store (`Mechanism` rows, `Surface` ids, inventory projections),
/// Maintain (inventory projections), Rest (Facts collectors name the mechanism
/// they feed).
pub mod Mechanism {
	/// A `getChannel(name)` caller in the renderer main process.
	///
	/// Used by: Store (Mechanism rows).
	pub const Get_Channel:&str = "getChannel";

	/// A `channel-registration('id', handler)` call registering a channel.
	///
	/// Used by: Store (Mechanism rows), Rest (`Facts::Channels` collector).
	pub const Channel_Registration:&str = "channel-registration";

	/// A main-process remote service declaration.
	///
	/// Used by: Store (Mechanism rows).
	pub const Register_Main_Process_Remote_Service:&str =
		"registerMainProcessRemoteService";

	/// A shared-process remote service declaration.
	///
	/// Used by: Store (Mechanism rows).
	pub const Register_Shared_Process_Remote_Service:&str =
		"registerSharedProcessRemoteService";

	/// An `ipcRenderer.invoke/send/on` call.
	///
	/// Used by: Store (Mechanism rows).
	pub const IPC_Renderer:&str = "ipcRenderer";

	/// An `IChannel.call(command, arg)` call.
	///
	/// Used by: Store (Mechanism rows).
	pub const Channel_Call:&str = "channel-call";

	/// A `createProxyIdentifier('MainThreadX')` declaration.
	///
	/// Used by: Store (Mechanism rows), Rest (`Facts::Proxies` collector).
	pub const Create_Proxy_Identifier:&str = "createProxyIdentifier";

	/// A `registerCommand('id', handler)` call.
	///
	/// Used by: Store (Mechanism rows), Rest (`Facts::Commands` collector).
	pub const Register_Command:&str = "registerCommand";

	/// A `registerKeybindingRule({ id, key })` call.
	///
	/// Used by: Store (Mechanism rows), Rest (`Facts::Keybindings` collector).
	pub const Register_Keybinding_Rule:&str = "registerKeybindingRule";

	/// An `appendMenuItem`/`appendMenuItems` call.
	///
	/// Used by: Store (Mechanism rows), Rest (`Facts::Menus` collector).
	pub const Append_Menu_Item:&str = "appendMenuItem";

	/// A `registerExtensionPoint({ extensionPoint })` call.
	///
	/// Used by: Store (Mechanism rows), Rest (`Facts` extension point
	/// collector).
	pub const Register_Extension_Point:&str = "registerExtensionPoint";

	/// A `service-decorator<T>('id')` declaration.
	///
	/// Used by: Store (Mechanism rows), Rest (`Facts::Services` collector).
	pub const Service_Decorator:&str = "service-decorator";

	/// An extension manifest `contributes.*` contribution.
	///
	/// Used by: Store (Mechanism rows).
	pub const Contributes:&str = "contributes";

	/// A `#[tauri::command]` / `invoke_handler!` command.
	///
	/// Used by: Store (Mechanism rows), Mountain (IPC dispatch).
	pub const Tauri_Command:&str = "tauri-command";

	/// A `vscode.<namespace>.<member>` API surface.
	///
	/// Used by: Store (Mechanism rows).
	pub const VSCode_API:&str = "vscode-api";

	/// A `sky://` channel name.
	///
	/// Used by: Store (Mechanism rows), Sky (bridge).
	pub const Sky_Channel:&str = "sky-channel";

	/// A `MountainIPCInvoke` method literal/prefix.
	///
	/// Used by: Store (Mechanism rows), Mountain (IPC dispatch), Rest
	/// (`Rewrite::Programs` Boot/Enablement programs).
	pub const Mountain_IPC_Invoke:&str = "mountain-ipc-invoke";

	/// A `Host.Contract` port.
	///
	/// Used by: Store (Mechanism rows), Host contracts.
	pub const Host_Port:&str = "host-port";
}

/// The planes a mechanism can belong to.
///
/// Used by: Store (`Mechanism` rows, `Surface` ids), Maintain (inventory
/// projections).
pub mod Plane {
	/// The renderer main process.
	///
	/// Used by: Store.
	pub const Renderer_Main:&str = "RendererMain";

	/// The renderer extension host.
	///
	/// Used by: Store.
	pub const Renderer_Ext_Host:&str = "RendererExtHost";

	/// The extension host main process.
	///
	/// Used by: Store.
	pub const Ext_Host_Main:&str = "ExtHostMain";

	/// The shared process.
	///
	/// Used by: Store.
	pub const Shared_Process:&str = "SharedProcess";

	/// The Sky bridge.
	///
	/// Used by: Store, Sky.
	pub const Sky_Bridge:&str = "SkyBridge";

	/// The Tauri host.
	///
	/// Used by: Store, Mountain.
	pub const Tauri:&str = "Tauri";

	/// An extension contribution.
	///
	/// Used by: Store.
	pub const Contribution:&str = "Contribution";

	/// A service declaration.
	///
	/// Used by: Store.
	pub const Service:&str = "Service";

	/// A host port.
	///
	/// Used by: Store.
	pub const Host:&str = "Host";

	/// A placed artefact.
	///
	/// Used by: Store.
	pub const Artifact:&str = "Artifact";
}

/// The markers and placeholders the Rest rewrite programs use.
///
/// Used by: Rest (`Rewrite::Programs`, `Rewrite::Loader`, `Rewrite::Worker`,
/// `Rewrite::OutputFolder`); the TS programs under
/// `Element/Rest/Configuration/Source/Rewrite/Programs` author the same mark
/// names.
pub mod Marker {
	/// The placeholder a template program uses for the matched source text.
	///
	/// Used by: Rest (`Rewrite::Programs`, the `Checkpoint` and `Boot/Main`
	/// TS programs).
	pub const Program_Anchor:&str = "__LAND_ANCHOR__";

	/// The `Boot` marker: the workbench's boot programs already ran.
	///
	/// Used by: Rest (`Rewrite::Programs::Boot`), the `Boot/Main.ts` program.
	pub const Boot:&str = "land:wb:main";

	/// The `Checkpoint` marker: the desktop main's boot marks already ran.
	///
	/// Used by: Rest (`Rewrite::Programs::Checkpoint`), the `Checkpoint/*.ts`
	/// programs.
	pub const Checkpoint:&str = "land:desktop:CP1:MainProcessService";

	/// The `Enablement` marker: the disabled-list bridge already ran.
	///
	/// Used by: Rest (`Rewrite::Programs::Enablement`), the `Enablement/*.ts`
	/// programs. Same spelling as `IPC::Extensions_Set_Disabled`.
	pub const Enablement:&str = super::IPC::Extensions_Set_Disabled;

	/// The loader's base-URL marker in `workbench.js`.
	///
	/// Used by: Rest (`Rewrite::Loader`).
	pub const Loader:&str = "/* __LAND_WORKBENCH_BASE_URL_REWRITTEN__ */";

	/// The worker-URL marker in rewritten worker callers.
	///
	/// Used by: Rest (`Rewrite::Worker`).
	pub const Worker:&str = "/* __LAND_WORKER_URLS_REWRITTEN__ */";

	/// The output-folder catch marker in `outputServices.js`.
	///
	/// Used by: Rest (`Rewrite::OutputFolder`).
	pub const Output_Folder_Catch:&str = "/* __LAND_OUTPUT_FOLDER_CATCH__ */";

	/// The `performance.mark` prefix for a rejected promise.
	///
	/// Used by: Rest (`Boot/Listeners.ts`), Mountain (diagnostics reader).
	pub const Error_Rejection:&str = "land:error:rejection:";

	/// The `performance.mark` prefix for an uncaught window error.
	///
	/// Used by: Rest (`Boot/Listeners.ts`), Mountain (diagnostics reader).
	pub const Error_Global:&str = "land:error:global:";

	/// The boot mark before the window configuration resolves.
	///
	/// Used by: Rest (`Boot/ResolveConfig.ts`).
	pub const Boot_Resolve_Config:&str = "land:wb:resolveConfig";

	/// The boot mark before `setupNLS(configuration)`.
	///
	/// Used by: Rest (`Boot/Backfill.ts`).
	pub const Boot_Setup_NLS:&str = "land:wb:setupNLS";

	/// The boot mark before the workbench module import.
	///
	/// Used by: Rest (`Boot/ImportModule.ts`).
	pub const Boot_Import_Module:&str = "land:wb:importModule";

	/// The boot mark after the workbench module import.
	///
	/// Used by: Rest (`Boot/ImportDone.ts`).
	pub const Boot_Import_Done:&str = "land:wb:importDone";

	/// The boot mark after `result.main(configuration)` completes.
	///
	/// Used by: Rest (`Boot/Main.ts`).
	pub const Boot_Main_Done:&str = "land:wb:mainDone";

	/// The boot mark when `result.main(configuration)` throws.
	///
	/// Used by: Rest (`Boot/Main.ts`).
	pub const Boot_Main_Error:&str = "land:wb:mainError";

	/// The phase mark prefix emitted by `lifecycle:advancePhase` calls.
	///
	/// Used by: Rest (`Boot/Main.ts`).
	pub const Boot_Phase:&str = "land:wb:phase:";
}

/// The `MountainIPCInvoke` method names the shell dispatches.
///
/// Used by: Mountain (`Binary::IPC::InvokeCommand`), Rest (the Boot and
/// Enablement TS programs under `Rewrite/Programs`).
pub mod IPC {
	/// The Tauri command the renderer invokes to reach Mountain's IPC.
	///
	/// Used by: Mountain (`Binary::IPC::InvokeCommand`), Rest (`Boot/Main.ts`,
	/// `Enablement/Store.ts`, `Enablement/Remove.ts`).
	pub const Mountain_Invoke:&str = "MountainIPCInvoke";

	/// The method that records a diagnostic line.
	///
	/// Used by: Mountain (diagnostics), Rest (`Boot/Main.ts`).
	pub const Diagnostic_Log:&str = "diagnostic:log";

	/// The method that advances the boot phase.
	///
	/// Used by: Mountain (lifecycle), Rest (`Boot/Main.ts`).
	pub const Lifecycle_Advance_Phase:&str = "lifecycle:advancePhase";

	/// The method that pushes the disabled-extension list to Mountain.
	///
	/// Used by: Mountain (extension registry), Rest (`Enablement/Store.ts`,
	/// `Enablement/Remove.ts`).
	pub const Extensions_Set_Disabled:&str = "extensions:setDisabled";
}

/// The status words the surface inventory rows carry.
///
/// Used by: Store (`Mechanism`, `Surface` validation), Maintain (inventory
/// projections).
pub mod Status {
	/// A collector derives the surface from the tree.
	///
	/// Used by: Store, Maintain.
	pub const Derived:&str = "Derived";

	/// No collector reads this mechanism yet.
	///
	/// Used by: Store, Maintain.
	pub const Pending:&str = "Pending";

	/// The mechanism is deliberately excluded from the inventory.
	///
	/// Used by: Store, Maintain.
	pub const Excluded:&str = "Excluded";
}
