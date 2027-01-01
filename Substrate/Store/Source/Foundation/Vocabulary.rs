//! # LibraryStore::Foundation::Vocabulary: the identifiers and markers the products share
//!
//! ## Contract
//!
//! - One barrel MUST hold the string identifiers crossing product boundaries:
//!   mechanism ids/planes, Rest rewrite markers, `MountainIPCInvoke` method
//!   names, `performance.mark` names.
//! - Each constant MUST state what the string names and which products use it;
//!   one constant per identifier.
//! - A value without an owner comment, a second spelling, or a TypeScript
//!   literal disagreeing with these constants MUST be refused.
//!
//! ## Limits
//!
//! - Rename is one edit; modules reference the constant, not the literal.
//! - Programs are authored against these names; drift is a rename in both
//!   places.
//!
//! ## Who reads this barrel
//!
//! - `Store`: `Mechanism` rows and `Surface` ids use `Mechanism`/`Plane`.
//! - `Rest`: `Rewrite::Shapes::Program`, `Rewrite::Resource::Loader`,
//!   `Rewrite::Resource::Worker` and `Rewrite::Resource::OutputFolder` use
//!   `Marker`; the TS programs under `Configuration/Source/Rewrite/Program`
//!   author the same mark and method names.
//! - `Mountain`: the IPC dispatcher and diagnostics read `IPC` method names.
//! - `Maintain`: inventory projections key on `Mechanism` ids.

/// The mechanism ids the surface inventory enumerates.
///
/// Used by: Store (`Mechanism` rows, `Surface` ids, inventory projections),
/// Maintain (inventory projections), Rest (Fact collectors name the mechanism
/// they feed).
pub mod Mechanism {
	/// A `getChannel(name)` caller in the renderer main process.
	///
	/// Used by: Store (Mechanism rows).
	pub const Get_Channel: &str = "getChannel";

	/// A `channel-registration('id', handler)` call registering a channel.
	///
	/// Used by: Store (Mechanism rows), Rest (`Fact::Declaration::Channels`
	/// collector).
	pub const Channel_Registration: &str = "channel-registration";

	/// A main-process remote service declaration.
	///
	/// Used by: Store (Mechanism rows).
	pub const Register_Main_Process_Remote_Service: &str =
		"registerMainProcessRemoteService";

	/// A shared-process remote service declaration.
	///
	/// Used by: Store (Mechanism rows).
	pub const Register_Shared_Process_Remote_Service: &str =
		"registerSharedProcessRemoteService";

	/// An `ipcRenderer.invoke/send/on` call.
	///
	/// Used by: Store (Mechanism rows).
	pub const IPC_Renderer: &str = "ipcRenderer";

	/// An `IChannel.call(command, arg)` call.
	///
	/// Used by: Store (Mechanism rows).
	pub const Channel_Call: &str = "channel-call";

	/// A `createProxyIdentifier('MainThreadX')` declaration.
	///
	/// Used by: Store (Mechanism rows), Rest (`Fact::Declaration::Proxies`
	/// collector).
	pub const Create_Proxy_Identifier: &str = "createProxyIdentifier";

	/// A `registerCommand('id', handler)` call.
	///
	/// Used by: Store (Mechanism rows), Rest (`Fact::Declaration::Commands`
	/// collector).
	pub const Register_Command: &str = "registerCommand";

	/// A `registerKeybindingRule({ id, key })` call.
	///
	/// Used by: Store (Mechanism rows), Rest (`Fact::Scan::Collect`
	/// keybinding rows).
	pub const Register_Keybinding_Rule: &str = "registerKeybindingRule";

	/// An `appendMenuItem`/`appendMenuItems` call.
	///
	/// Used by: Store (Mechanism rows), Rest (`Fact::Member::Menus`
	/// collector).
	pub const Append_Menu_Item: &str = "appendMenuItem";

	/// A `registerExtensionPoint({ extensionPoint })` call.
	///
	/// Used by: Store (Mechanism rows), Rest (`Fact::Scan::Collect`
	/// extension-point rows).
	pub const Register_Extension_Point: &str = "registerExtensionPoint";

	/// A `service-decorator<T>('id')` declaration.
	///
	/// Used by: Store (Mechanism rows), Rest (`Fact::Declaration::Services`
	/// collector).
	pub const Service_Decorator: &str = "service-decorator";

	/// An extension manifest `contributes.*` contribution.
	///
	/// Used by: Store (Mechanism rows).
	pub const Contributes: &str = "contributes";

	/// A `#[tauri::command]` / `invoke_handler!` command.
	///
	/// Used by: Store (Mechanism rows), Mountain (IPC dispatch).
	pub const Tauri_Command: &str = "tauri-command";

	/// A `vscode.<namespace>.<member>` API surface.
	///
	/// Used by: Store (Mechanism rows).
	pub const VSCode_API: &str = "vscode-api";

	/// A `sky://` channel name.
	///
	/// Used by: Store (Mechanism rows), Sky (bridge).
	pub const Sky_Channel: &str = "sky-channel";

	/// A `MountainIPCInvoke` method literal/prefix.
	///
	/// Used by: Store (Mechanism rows), Mountain (IPC dispatch), Rest
	/// (`Rewrite::Shapes::Program` Boot/Enablement programs).
	pub const Mountain_IPC_Invoke: &str = "mountain-ipc-invoke";

	/// A `Host.Contract` port.
	///
	/// Used by: Store (Mechanism rows), Host contracts.
	pub const Host_Port: &str = "host-port";

	/// A proxy interface method joined from `Proxy` and `Schema`.
	///
	/// Used by: Store (`Inventory::Join::Proxy_Methods`, `Mechanism` rows).
	pub const Proxy_Method: &str = "proxy-method";

	/// A route surface joined from `Route` and `Command`.
	///
	/// Used by: Store (`Inventory::Join::Command_Routes`, `Mechanism` rows).
	pub const Route: &str = "route";

	/// A service boundary surface joined from `Boundary` and `Service`.
	///
	/// Used by: Store (`Inventory::Join::Service_Boundaries`, `Mechanism`
	/// rows).
	pub const Boundary: &str = "boundary";
}

/// The planes a mechanism can belong to.
///
/// Used by: Store (`Mechanism` rows, `Surface` ids), Maintain (inventory
/// projections).
pub mod Plane {
	/// The renderer main process.
	///
	/// Used by: Store.
	pub const Renderer_Main: &str = "RendererMain";

	/// The renderer extension host.
	///
	/// Used by: Store.
	pub const Renderer_Ext_Host: &str = "RendererExtHost";

	/// The extension host main process.
	///
	/// Used by: Store.
	pub const Ext_Host_Main: &str = "ExtHostMain";

	/// The shared process.
	///
	/// Used by: Store.
	pub const Shared_Process: &str = "SharedProcess";

	/// The Sky bridge.
	///
	/// Used by: Store, Sky.
	pub const Sky_Bridge: &str = "SkyBridge";

	/// The Tauri host.
	///
	/// Used by: Store, Mountain.
	pub const Tauri: &str = "Tauri";

	/// An extension contribution.
	///
	/// Used by: Store.
	pub const Contribution: &str = "Contribution";

	/// A service declaration.
	///
	/// Used by: Store.
	pub const Service: &str = "Service";

	/// A host port.
	///
	/// Used by: Store.
	pub const Host: &str = "Host";

	/// A placed artefact.
	///
	/// Used by: Store.
	pub const Artifact: &str = "Artifact";

	/// A proxy interface method surface.
	///
	/// Used by: Store (`Inventory::Join::Proxy_Methods`, `Surface` rows).
	pub const Proxy: &str = "Proxy";

	/// A route surface.
	///
	/// Used by: Store (`Inventory::Join::Command_Routes`, `Surface` rows).
	pub const Route: &str = "Route";

	/// A service boundary surface.
	///
	/// Used by: Store (`Inventory::Join::Service_Boundaries`, `Surface` rows).
	pub const Boundary: &str = "Boundary";
}

/// The markers and placeholders the Rest rewrite programs use.
///
/// Used by: Rest (`Rewrite::Shapes::Program`, `Rewrite::Resource::Loader`,
/// `Rewrite::Resource::Worker`, `Rewrite::Resource::OutputFolder`); the TS
/// programs under `Element/Rest/Configuration/Source/Rewrite/Program` author
/// the same mark names.
pub mod Marker {
	/// The placeholder a template program uses for the matched source text.
	///
	/// Used by: Rest (`Rewrite::Shapes::Program`, the `Checkpoint` and
	/// `Boot/Main` TS programs).
	pub const Program_Anchor: &str = "__LAND_ANCHOR__";

	/// The `Boot` marker: the workbench's boot programs already ran.
	///
	/// Used by: Rest (`Rewrite::Shapes::Program::Boot`), the `Boot/Main.ts`
	/// program.
	pub const Boot: &str = "land:wb:main";

	/// The `Checkpoint` marker: the desktop main's boot marks already ran.
	///
	/// Used by: Rest (`Rewrite::Shapes::Program::Checkpoint`), the
	/// `Checkpoint/*.ts` programs.
	pub const Checkpoint: &str = "land:desktop:CP1:MainProcessService";

	/// The `Enablement` marker: the disabled-list bridge already ran.
	///
	/// Used by: Rest (`Rewrite::Shapes::Program::Enablement`), the
	/// `Enablement/*.ts` programs. Same spelling as
	/// `IPC::Extensions_Set_Disabled`.
	pub const Enablement: &str = super::IPC::Extensions_Set_Disabled;

	/// The configuration overlay marker (`IConfigurationService.getValue`
	/// consult).
	///
	/// Used by: Rest (`Rewrite::Shapes::Program::Configuration`), the
	/// `Configuration/Overlay.ts` program.
	pub const Override_Config: &str = "__CEL_OVERRIDE_CONFIG__";

	/// The storage overlay marker (`AbstractStorageService` reads).
	///
	/// Used by: Rest (`Rewrite::Shapes::Program::Enablement`), the
	/// `Enablement/Get*.ts` programs.
	pub const Override_Storage: &str = "__CEL_OVERRIDE_STORAGE__";

	/// The `Drag` marker: the titlebar drag-region stamp already ran.
	///
	/// Used by: Rest (`Rewrite::Shapes::Program::Drag`), the `Drag/Titlebar.ts`
	/// program.
	pub const Titlebar_Drag: &str = "land:titlebar:drag";

	/// The `WebViewPolyfills` payload marker.
	///
	/// Used by: Rest (`Rewrite::Shapes::Payload`), the
	/// `Payload/WebViewPolyfills.ts` program.
	pub const Payload_WebView: &str = "__LAND_WEBVIEW_POLYFILLS__";

	/// The `DisableLazyPaint` payload marker.
	///
	/// Used by: Rest (`Rewrite::Shapes::Payload`), the
	/// `Payload/DisableLazyPaint.ts` program.
	pub const Payload_Lazy_Paint: &str = "__LAND_DISABLE_LAZY_PAINT__";

	/// The `WorkbenchInteractivity` payload marker.
	///
	/// Used by: Rest (`Rewrite::Shapes::Payload`), the
	/// `Payload/WorkbenchInteractivity.ts` program.
	pub const Payload_Interactivity: &str =
		"__LAND_WORKBENCH_INTERACTIVITY_CSS_V2__";

	/// The `WorkbenchPaintPrime` payload marker.
	///
	/// Used by: Rest (`Rewrite::Shapes::Payload`), the
	/// `Payload/WorkbenchPaintPrime.ts` program.
	pub const Payload_Paint_Prime: &str = "__LAND_WORKBENCH_PAINT_PRIME_V2__";

	/// The `MacTitlebarOffset` payload marker.
	///
	/// Used by: Rest (`Rewrite::Shapes::Payload`), the
	/// `Payload/MacTitlebarOffset.ts` program.
	pub const Payload_Mac_Titlebar: &str = "__LAND_MAC_TITLEBAR_OFFSET__";

	/// The `TitlebarIcon` payload marker.
	///
	/// Used by: Rest (`Rewrite::Shapes::Payload`), the
	/// `Payload/TitlebarIcon.ts` program.
	pub const Payload_Titlebar_Icon: &str = "__LAND_TITLEBAR_ICON__";

	/// The `PartZIndex` payload marker.
	///
	/// Used by: Rest (`Rewrite::Shapes::Payload`), the `Payload/PartZIndex.ts`
	/// program. The payload is currently disabled in
	/// `Rewrite::Shapes::Payload::Table::Payload_Table::Disabled`, so this
	/// marker is not emitted until `"PartZIndex"` is removed from that list.
	pub const Payload_Part_Z: &str = "__LAND_PART_ZINDEX__";

	/// The `TelemetryConsentOff` payload marker.
	///
	/// Used by: Rest (`Rewrite::Shapes::Payload`), the
	/// `Payload/TelemetryConsentOff.ts` program.
	pub const Payload_Telemetry_Off: &str = "__LAND_TELEMETRY_CONSENT_OFF__";

	/// The `StripBackgroundPolling` payload marker.
	///
	/// Used by: Rest (`Rewrite::Shapes::Payload`), the
	/// `Payload/StripBackgroundPolling.ts` program.
	pub const Payload_Polling: &str = "__LAND_STRIP_BACKGROUND_POLLING__";

	/// The `EagerLifecyclePhase` payload marker.
	///
	/// Used by: Rest (`Rewrite::Shapes::Payload`), the
	/// `Payload/EagerLifecyclePhase.ts` program.
	pub const Payload_Eager_Lifecycle: &str = "__LAND_EAGER_LIFECYCLE_PHASE__";

	/// The `EagerExtensionActivation` payload marker.
	///
	/// Used by: Rest (`Rewrite::Shapes::Payload`), the
	/// `Payload/EagerExtensionActivation.ts` program.
	pub const Payload_Eager_Activation: &str =
		"__LAND_EAGER_EXTENSION_ACTIVATION__";

	/// The `EagerIdleValue` payload marker.
	///
	/// Used by: Rest (`Rewrite::Shapes::Payload`), the
	/// `Payload/EagerIdleValue.ts` program.
	pub const Payload_Eager_Idle: &str = "__LAND_EAGER_IDLE_VALUE__";

	/// The editor GPU-layer stylesheet marker.
	///
	/// Used by: Rest (`Rewrite::Shapes::Payload::Files`), the
	/// `Style/EditorGPULayer.css` sheet.
	pub const Payload_Editor_GPU: &str = "__LAND_EDITOR_GPU_LAYER__";

	/// The terminal GPU-layer stylesheet marker.
	///
	/// Used by: Rest (`Rewrite::Shapes::Payload::Files`), the
	/// `Style/TerminalGPULayer.css` sheet.
	pub const Payload_Terminal_GPU: &str = "__LAND_TERMINAL_GPU_LAYER__";

	/// The polyfill telemetry hook payload marker.
	///
	/// Used by: Rest (`Rewrite::Shapes::Payload`), the `Polyfill/Telemetry.ts`
	/// bundle.
	pub const Payload_Polyfill_Telemetry: &str =
		"__LAND_POLYFILL_TELEMETRY_LOADED__";

	/// The `vscode-file://` / protocol fetch shim payload marker.
	///
	/// Used by: Rest (`Rewrite::Shapes::Payload`), the
	/// `Polyfill/FileProtocol.ts` bundle.
	pub const Payload_Polyfill_File_Protocol: &str =
		"__LAND_POLYFILL_FILE_PROTOCOL__";

	/// The Electron `ipcRenderer` shim payload marker.
	///
	/// Used by: Rest (`Rewrite::Shapes::Payload`), the
	/// `Polyfill/IPCRenderer.ts` bundle.
	pub const Payload_Polyfill_IPC: &str = "__LAND_POLYFILL_IPC_RENDERER__";

	/// The `process` shim payload marker.
	///
	/// Used by: Rest (`Rewrite::Shapes::Payload`), the `Polyfill/Process.ts`
	/// bundle.
	pub const Payload_Polyfill_Process: &str = "__LAND_POLYFILL_PROCESS__";

	/// The loader's base-URL marker in `workbench.js`.
	///
	/// Used by: Rest (`Rewrite::Resource::Loader`).
	pub const Loader: &str = "/* __LAND_WORKBENCH_BASE_URL_REWRITTEN__ */";

	/// The browser workbench secret-storage provider rewrite marker.
	///
	/// Used by: Rest (`Rewrite::Resource::SecretStorage`).
	pub const Secret_Storage_Provider: &str =
		"/* __LAND_SECRET_STORAGE_PROVIDER_REWRITTEN__ */";

	/// The global the route boot installs the native workbench secret provider
	/// on.
	///
	/// Used by: Rest (`Rewrite::Resource::SecretStorage`), Sky
	/// (`Bridge/Function/InstallSecretStorageProvider`).
	pub const Secret_Storage_Provider_Global: &str =
		"__LAND_SECRET_STORAGE_PROVIDER__";

	/// The worker-URL marker in rewritten worker callers.
	///
	/// Used by: Rest (`Rewrite::Resource::Worker`).
	pub const Worker: &str = "/* __LAND_WORKER_URLS_REWRITTEN__ */";

	/// The output-folder catch marker in `outputServices.js`.
	///
	/// Used by: Rest (`Rewrite::Resource::OutputFolder`).
	pub const Output_Folder_Catch: &str = "/* __LAND_OUTPUT_FOLDER_CATCH__ */";

	/// The icon-stylesheet URL rewrite marker in `iconsStyleSheet.js`.
	///
	/// Used by: Rest (`Rewrite::Resource::Icon`).
	pub const Icon_Stylesheet: &str =
		"/* __LAND_ICONS_STYLESHEET_URL_REWRITE_V2__ */";

	/// The file-icon-theme URL rewrite marker in `fileIconThemeData.js`.
	///
	/// Used by: Rest (`Rewrite::Resource::Icon`).
	pub const Icon_Theme: &str =
		"/* __LAND_FILE_ICON_THEME_URL_REWRITE_V2__ */";

	/// The file-icon-theme storage URL rebase marker in `fileIconThemeData.js`.
	///
	/// Used by: Rest (`Rewrite::Resource::Icon`).
	pub const Icon_Theme_Storage: &str =
		"/* __LAND_FILE_ICON_THEME_STORAGE_REBASE_V1__ */";

	/// The `performance.mark` prefix for a rejected promise.
	///
	/// Used by: Rest (`Boot/Listeners.ts`), Mountain (diagnostics reader).
	pub const Error_Rejection: &str = "land:error:rejection:";

	/// The `performance.mark` prefix for an uncaught window error.
	///
	/// Used by: Rest (`Boot/Listeners.ts`), Mountain (diagnostics reader).
	pub const Error_Global: &str = "land:error:global:";

	/// The marker line the sequential loader module carries.
	///
	/// Used by: Rest (`Sequential`, `Sequential/Loader.ts`).
	pub const Sequential_Loader: &str =
		"/*! Sequential dynamic import loader */";

	/// The boot mark before the window configuration resolves.
	///
	/// Used by: Rest (`Boot/ResolveConfig.ts`).
	pub const Boot_Resolve_Config: &str = "land:wb:resolveConfig";

	/// The boot mark before `setupNLS(configuration)`.
	///
	/// Used by: Rest (`Boot/Backfill.ts`).
	pub const Boot_Setup_NLS: &str = "land:wb:setupNLS";

	/// The boot mark before the workbench module import.
	///
	/// Used by: Rest (`Boot/ImportModule.ts`).
	pub const Boot_Import_Module: &str = "land:wb:importModule";

	/// The boot mark after the workbench module import.
	///
	/// Used by: Rest (`Boot/ImportDone.ts`).
	pub const Boot_Import_Done: &str = "land:wb:importDone";

	/// The boot mark after `result.main(configuration)` completes.
	///
	/// Used by: Rest (`Boot/Main.ts`).
	pub const Boot_Main_Done: &str = "land:wb:mainDone";

	/// The boot mark when `result.main(configuration)` throws.
	///
	/// Used by: Rest (`Boot/Main.ts`).
	pub const Boot_Main_Error: &str = "land:wb:mainError";

	/// The phase mark prefix emitted by `lifecycle:advancePhase` calls.
	///
	/// Used by: Rest (`Boot/Main.ts`).
	pub const Boot_Phase: &str = "land:wb:phase:";
}

/// The `MountainIPCInvoke` method names the shell dispatches.
///
/// Used by: Mountain (`Binary::IPC::InvokeCommand`), Rest (the Boot and
/// Enablement TS programs under `Rewrite/Program`).
///
/// Wire ownership: every constant whose value is a Wind <-> Mountain channel
/// wire mirrors `Common::IPC::Channel` (`Element/Common/Configuration/Source/
/// Workbench/IPC/Channel.rs`), which owns the channel strings that `Codegen
/// Sync` mirrors to Wind's TypeScript registry. `Common` depends on `Store`, so
/// `Store` cannot import `Channel`; a constant here that names a channel MUST
/// hold the same value, guarded by `Common::Test::IPCVocabulary`
/// (`Element/Common/Test/IPCVocabulary.rs`).
pub mod IPC {
	/// The Tauri command the renderer invokes to reach Mountain's IPC.
	///
	/// Used by: Mountain (`Binary::IPC::InvokeCommand`), Rest (`Boot/Main.ts`,
	/// `Enablement/Store.ts`, `Enablement/Remove.ts`).
	pub const Mountain_Invoke: &str = "MountainIPCInvoke";

	/// The method that records a diagnostic line.
	///
	/// Used by: Mountain (diagnostics), Rest (`Boot/Main.ts`).
	pub const Diagnostic_Log: &str = "diagnostic:log";

	/// The method that advances the boot phase.
	///
	/// Used by: Mountain (lifecycle), Rest (`Boot/Main.ts`).
	pub const Lifecycle_Advance_Phase: &str = "lifecycle:advancePhase";

	/// The method that pushes the disabled-extension list to Mountain.
	///
	/// Used by: Mountain (extension registry), Rest (`Enablement/Store.ts`,
	/// `Enablement/Remove.ts`).
	pub const Extensions_Set_Disabled: &str = "extensions:setDisabled";

	/// The method that reads the current boot phase.
	///
	/// Used by: Mountain (`Lifecycle::Router`), Wind (lifecycle service).
	pub const Lifecycle_Get_Phase: &str = "lifecycle:getPhase";

	/// The method that resolves when the boot reaches a phase.
	///
	/// Used by: Mountain (`Lifecycle::Router`), Wind (lifecycle service).
	pub const Lifecycle_When_Phase: &str = "lifecycle:whenPhase";

	/// The method that sets the boot phase by name.
	///
	/// Used by: Mountain (`Lifecycle::Router`), Wind (lifecycle service).
	pub const Lifecycle_Set_Phase: &str = "lifecycle:setPhase";

	/// The method that requests a clean shutdown.
	///
	/// Used by: Mountain (`Lifecycle::Router`), Wind (lifecycle service).
	pub const Lifecycle_Request_Shutdown: &str = "lifecycle:requestShutdown";

	// ---- extensions ----

	/// Wire method `extensions:activate`.
	///
	/// Used by: Mountain
	/// (`WindServiceHandlers/Extensions/ExtensionsRouter.rs`), Wind
	/// (`extensions`).
	pub const Extensions_Activate: &str = "extensions:activate";

	/// Wire method `extensions:download`.
	///
	/// Used by: Mountain
	/// (`WindServiceHandlers/Extensions/ExtensionsRouter.rs`), Wind
	/// (`extensions`).
	pub const Extensions_Download: &str = "extensions:download";

	/// Wire method `extensions:get`.
	///
	/// Used by: Mountain
	/// (`WindServiceHandlers/Extensions/ExtensionsRouter.rs`), Wind
	/// (`extensions`).
	pub const Extensions_Get: &str = "extensions:get";

	/// Wire method `extensions:getAll`.
	///
	/// Used by: Mountain
	/// (`WindServiceHandlers/Extensions/ExtensionsRouter.rs`), Wind
	/// (`extensions`).
	pub const Extensions_Get_All: &str = "extensions:getAll";

	/// Wire method `extensions:getCoreTranslation`.
	///
	/// Used by: Mountain
	/// (`WindServiceHandlers/Extensions/ExtensionsRouter.rs`), Wind
	/// (`extensions`).
	pub const Extensions_Get_Core_Translation: &str =
		"extensions:getCoreTranslation";

	/// Wire method `extensions:getExtensions`.
	///
	/// Used by: Mountain
	/// (`WindServiceHandlers/Extensions/ExtensionsRouter.rs`), Wind
	/// (`extensions`).
	pub const Extensions_Get_Extensions: &str = "extensions:getExtensions";

	/// Wire method `extensions:getExtensionsControlManifest`.
	///
	/// Used by: Mountain
	/// (`WindServiceHandlers/Extensions/ExtensionsRouter.rs`), Wind
	/// (`extensions`).
	pub const Extensions_Get_Extensions_Control_Manifest: &str =
		"extensions:getExtensionsControlManifest";

	/// Wire method `extensions:getInstalled`.
	///
	/// Used by: Mountain
	/// (`WindServiceHandlers/Extensions/ExtensionsRouter.rs`), Wind
	/// (`extensions`).
	pub const Extensions_Get_Installed: &str = "extensions:getInstalled";

	/// Wire method `extensions:getManifest`.
	///
	/// Used by: Mountain
	/// (`WindServiceHandlers/Extensions/ExtensionsRouter.rs`), Wind
	/// (`extensions`).
	pub const Extensions_Get_Manifest: &str = "extensions:getManifest";

	/// Wire method `extensions:getRecommendations`.
	///
	/// Used by: Mountain
	/// (`WindServiceHandlers/Extensions/ExtensionsRouter.rs`), Wind
	/// (`extensions`).
	pub const Extensions_Get_Recommendations: &str =
		"extensions:getRecommendations";

	/// Wire method `extensions:getUninstalled`.
	///
	/// Used by: Mountain
	/// (`WindServiceHandlers/Extensions/ExtensionsRouter.rs`), Wind
	/// (`extensions`).
	pub const Extensions_Get_Uninstalled: &str = "extensions:getUninstalled";

	/// Wire method `extensions:install`.
	///
	/// Used by: Mountain
	/// (`WindServiceHandlers/Extensions/ExtensionsRouter.rs`), Wind
	/// (`extensions`).
	pub const Extensions_Install: &str = "extensions:install";

	/// Wire method `extensions:isActive`.
	///
	/// Used by: Mountain
	/// (`WindServiceHandlers/Extensions/ExtensionsRouter.rs`), Wind
	/// (`extensions`).
	pub const Extensions_Is_Active: &str = "extensions:isActive";

	/// Wire method `extensions:query`.
	///
	/// Used by: Mountain
	/// (`WindServiceHandlers/Extensions/ExtensionsRouter.rs`), Wind
	/// (`extensions`).
	pub const Extensions_Query: &str = "extensions:query";

	/// Wire method `extensions:reinstall`.
	///
	/// Used by: Mountain
	/// (`WindServiceHandlers/Extensions/ExtensionsRouter.rs`), Wind
	/// (`extensions`).
	pub const Extensions_Reinstall: &str = "extensions:reinstall";

	/// Wire method `extensions:resetPinnedStateForAllUserExtensions`.
	///
	/// Used by: Mountain
	/// (`WindServiceHandlers/Extensions/ExtensionsRouter.rs`), Wind
	/// (`extensions`).
	pub const Extensions_Reset_Pinned_State_For_All_User_Extensions: &str =
		"extensions:resetPinnedStateForAllUserExtensions";

	/// Wire method `extensions:scanSystemExtensions`.
	///
	/// Used by: Mountain
	/// (`WindServiceHandlers/Extensions/ExtensionsRouter.rs`), Wind
	/// (`extensions`).
	pub const Extensions_Scan_System_Extensions: &str =
		"extensions:scanSystemExtensions";

	/// Wire method `extensions:scanUserExtensions`.
	///
	/// Used by: Mountain
	/// (`WindServiceHandlers/Extensions/ExtensionsRouter.rs`), Wind
	/// (`extensions`).
	pub const Extensions_Scan_User_Extensions: &str =
		"extensions:scanUserExtensions";

	/// Wire method `extensions:search`.
	///
	/// Used by: Mountain
	/// (`WindServiceHandlers/Extensions/ExtensionsRouter.rs`), Wind
	/// (`extensions`).
	pub const Extensions_Search: &str = "extensions:search";

	/// Wire method `extensions:uninstall`.
	///
	/// Used by: Mountain
	/// (`WindServiceHandlers/Extensions/ExtensionsRouter.rs`), Wind
	/// (`extensions`).
	pub const Extensions_Uninstall: &str = "extensions:uninstall";

	/// Wire method `extensions:updateMetadata`.
	///
	/// Used by: Mountain
	/// (`WindServiceHandlers/Extensions/ExtensionsRouter.rs`), Wind
	/// (`extensions`).
	pub const Extensions_Update_Metadata: &str = "extensions:updateMetadata";

	// ---- git ----

	/// Wire method `git:cancel`.
	///
	/// Used by: Mountain (`WindServiceHandlers/Git/Router.rs`), Wind (`git`).
	pub const Git_Cancel: &str = "git:cancel";

	/// Wire method `git:checkout`.
	///
	/// Used by: Mountain (`WindServiceHandlers/Git/Router.rs`), Wind (`git`).
	pub const Git_Checkout: &str = "git:checkout";

	/// Wire method `git:clone`.
	///
	/// Used by: Mountain (`WindServiceHandlers/Git/Router.rs`), Wind (`git`).
	pub const Git_Clone: &str = "git:clone";

	/// Wire method `git:exec`.
	///
	/// Used by: Mountain (`WindServiceHandlers/Git/Router.rs`), Wind (`git`).
	pub const Git_Exec: &str = "git:exec";

	/// Wire method `git:fetch`.
	///
	/// Used by: Mountain (`WindServiceHandlers/Git/Router.rs`), Wind (`git`).
	pub const Git_Fetch: &str = "git:fetch";

	/// Wire method `git:isAvailable`.
	///
	/// Used by: Mountain (`WindServiceHandlers/Git/Router.rs`), Wind (`git`).
	pub const Git_Is_Available: &str = "git:isAvailable";

	/// Wire method `git:pull`.
	///
	/// Used by: Mountain (`WindServiceHandlers/Git/Router.rs`), Wind (`git`).
	pub const Git_Pull: &str = "git:pull";

	/// Wire method `git:push`.
	///
	/// Used by: Mountain (`WindServiceHandlers/Git/Router.rs`), Wind (`git`).
	pub const Git_Push: &str = "git:push";

	/// Wire method `git:revListCount`.
	///
	/// Used by: Mountain (`WindServiceHandlers/Git/Router.rs`), Wind (`git`).
	pub const Git_Rev_List_Count: &str = "git:revListCount";

	/// Wire method `git:revParse`.
	///
	/// Used by: Mountain (`WindServiceHandlers/Git/Router.rs`), Wind (`git`).
	pub const Git_Rev_Parse: &str = "git:revParse";

	// ---- history ----

	/// Wire method `history:canGoBack`.
	///
	/// Used by: Mountain (`WindServiceHandlers/History.rs`), Wind (`history`).
	pub const History_Can_Go_Back: &str = "history:canGoBack";

	/// Wire method `history:canGoForward`.
	///
	/// Used by: Mountain (`WindServiceHandlers/History.rs`), Wind (`history`).
	pub const History_Can_Go_Forward: &str = "history:canGoForward";

	/// Wire method `history:clear`.
	///
	/// Used by: Mountain (`WindServiceHandlers/History.rs`), Wind (`history`).
	pub const History_Clear: &str = "history:clear";

	/// Wire method `history:getStack`.
	///
	/// Used by: Mountain (`WindServiceHandlers/History.rs`), Wind (`history`).
	pub const History_Get_Stack: &str = "history:getStack";

	/// Wire method `history:goBack`.
	///
	/// Used by: Mountain (`WindServiceHandlers/History.rs`), Wind (`history`).
	pub const History_Go_Back: &str = "history:goBack";

	/// Wire method `history:goForward`.
	///
	/// Used by: Mountain (`WindServiceHandlers/History.rs`), Wind (`history`).
	pub const History_Go_Forward: &str = "history:goForward";

	/// Wire method `history:push`.
	///
	/// Used by: Mountain (`WindServiceHandlers/History.rs`), Wind (`history`).
	pub const History_Push: &str = "history:push";

	// ---- label ----

	/// Wire method `label:getBase`.
	///
	/// Used by: Mountain (`WindServiceHandlers/Label.rs`), Wind (`label`).
	pub const Label_Get_Base: &str = "label:getBase";

	/// Wire method `label:getUri`.
	///
	/// Used by: Mountain (`WindServiceHandlers/Label.rs`), Wind (`label`).
	pub const Label_Get_URI: &str = "label:getUri";

	/// Wire method `label:getWorkspace`.
	///
	/// Used by: Mountain (`WindServiceHandlers/Label.rs`), Wind (`label`).
	pub const Label_Get_Workspace: &str = "label:getWorkspace";

	// ---- output ----

	/// Wire method `output:appendLine`.
	///
	/// Used by: Mountain (`WindServiceHandlers/Output/OutputRouter.rs`), Wind
	/// (`output`).
	pub const Output_Append_Line: &str = "output:appendLine";

	/// Wire method `output:clear`.
	///
	/// Used by: Mountain (`WindServiceHandlers/Output/OutputRouter.rs`), Wind
	/// (`output`).
	pub const Output_Clear: &str = "output:clear";

	/// Wire method `output:create`.
	///
	/// Used by: Mountain (`WindServiceHandlers/Output/OutputRouter.rs`), Wind
	/// (`output`).
	pub const Output_Create: &str = "output:create";

	/// Wire method `output:dispose`.
	///
	/// Used by: Mountain (`WindServiceHandlers/Output/OutputRouter.rs`), Wind
	/// (`output`).
	pub const Output_Dispose: &str = "output:dispose";

	/// Wire method `output:replace`.
	///
	/// Used by: Mountain (`WindServiceHandlers/Output/OutputRouter.rs`), Wind
	/// (`output`).
	pub const Output_Replace: &str = "output:replace";

	/// Wire method `output:show`.
	///
	/// Used by: Mountain (`WindServiceHandlers/Output/OutputRouter.rs`), Wind
	/// (`output`).
	pub const Output_Show: &str = "output:show";

	// ---- search ----

	/// Wire method `search:cancel`.
	///
	/// Used by: Mountain (`WindServiceHandlers/Search/SearchRouter.rs`), Wind
	/// (`search`).
	pub const Search_Cancel: &str = "search:cancel";

	/// Wire method `search:clearCache`.
	///
	/// Used by: Mountain (`WindServiceHandlers/Search/SearchRouter.rs`), Wind
	/// (`search`).
	pub const Search_Clear_Cache: &str = "search:clearCache";

	/// Wire method `search:fileSearch`.
	///
	/// Used by: Mountain (`WindServiceHandlers/Search/SearchRouter.rs`), Wind
	/// (`search`).
	pub const Search_File_Search: &str = "search:fileSearch";

	/// Wire method `search:findFiles`.
	///
	/// Used by: Mountain (`WindServiceHandlers/Search/SearchRouter.rs`), Wind
	/// (`search`).
	pub const Search_Find_Files: &str = "search:findFiles";

	/// Wire method `search:findInFiles`.
	///
	/// Used by: Mountain (`WindServiceHandlers/Search/SearchRouter.rs`), Wind
	/// (`search`).
	pub const Search_Find_In_Files: &str = "search:findInFiles";

	/// Wire method `search:onDidChangeResult`.
	///
	/// Used by: Mountain (`WindServiceHandlers/Search/SearchRouter.rs`), Wind
	/// (`search`).
	pub const Search_On_Did_Change_Result: &str = "search:onDidChangeResult";

	/// Wire method `search:searchFile`.
	///
	/// Used by: Mountain (`WindServiceHandlers/Search/SearchRouter.rs`), Wind
	/// (`search`).
	pub const Search_Search_File: &str = "search:searchFile";

	/// Wire method `search:searchText`.
	///
	/// Used by: Mountain (`WindServiceHandlers/Search/SearchRouter.rs`), Wind
	/// (`search`).
	pub const Search_Search_Text: &str = "search:searchText";

	/// Wire method `search:textSearch`.
	///
	/// Used by: Mountain (`WindServiceHandlers/Search/SearchRouter.rs`), Wind
	/// (`search`).
	pub const Search_Text_Search: &str = "search:textSearch";

	// ---- themes ----

	/// Wire method `themes:getActive`.
	///
	/// Used by: Mountain (`WindServiceHandlers/Themes.rs`), Wind (`themes`).
	pub const Themes_Get_Active: &str = "themes:getActive";

	/// Wire method `themes:list`.
	///
	/// Used by: Mountain (`WindServiceHandlers/Themes.rs`), Wind (`themes`).
	pub const Themes_List: &str = "themes:list";

	/// Wire method `themes:set`.
	///
	/// Used by: Mountain (`WindServiceHandlers/Themes.rs`), Wind (`themes`).
	pub const Themes_Set: &str = "themes:set";

	// ---- workspaces ----

	/// Wire method `workspaces:enterWorkspace`.
	///
	/// Used by: Mountain (`WindServiceHandlers/Workspaces/EnterWorkSpace.rs`),
	/// Wind (`workspaces`).
	pub const Workspaces_Enter_Workspace: &str = "workspaces:enterWorkspace";

	/// Wire method `workspaces:getDirtyWorkspaces`.
	///
	/// Used by: Mountain (`WindServiceHandlers/?`), Wind (`workspaces`).
	pub const Workspaces_Get_Dirty_Workspaces: &str =
		"workspaces:getDirtyWorkspaces";

	/// Wire method `workspaces:getFolders`.
	///
	/// Used by: Mountain (`WindServiceHandlers/?`), Wind (`workspaces`).
	pub const Workspaces_Get_Folders: &str = "workspaces:getFolders";

	/// Wire method `workspaces:getName`.
	///
	/// Used by: Mountain (`WindServiceHandlers/?`), Wind (`workspaces`).
	pub const Workspaces_Get_Name: &str = "workspaces:getName";

	/// Wire method `workspaces:getRecentlyOpened`.
	///
	/// Used by: Mountain
	/// (`WindServiceHandlers/Workspaces/WorkSpacesRouter.rs`), Wind
	/// (`workspaces`).
	pub const Workspaces_Get_Recently_Opened: &str =
		"workspaces:getRecentlyOpened";

	/// Wire method `workspaces:getWorkSpaceName`.
	///
	/// Used by: Mountain (`WindServiceHandlers/?`), Wind (`workspaces`).
	pub const Workspaces_Get_Work_Space_Name: &str =
		"workspaces:getWorkSpaceName";

	/// Wire method `workspaces:getWorkspace`.
	///
	/// Used by: Mountain (`WindServiceHandlers/?`), Wind (`workspaces`).
	pub const Workspaces_Get_Workspace: &str = "workspaces:getWorkspace";

	/// Wire method `workspaces:getWorkspaceFolders`.
	///
	/// Used by: Mountain (`WindServiceHandlers/?`), Wind (`workspaces`).
	pub const Workspaces_Get_Workspace_Folders: &str =
		"workspaces:getWorkspaceFolders";

	/// Wire method `workspaces:getWorkspaceIdentifier`.
	///
	/// Used by: Mountain (`WindServiceHandlers/?`), Wind (`workspaces`).
	pub const Workspaces_Get_Workspace_Identifier: &str =
		"workspaces:getWorkspaceIdentifier";

	/// Wire method `workspaces:onDidChangeWorkspaceFolders`.
	///
	/// Used by: Mountain (`WindServiceHandlers/DispatchMatch.rs`), Wind
	/// (`workspaces`).
	pub const Workspaces_On_Did_Change_Workspace_Folders: &str =
		"workspaces:onDidChangeWorkspaceFolders";

	/// Wire method `workspaces:onDidChangeWorkspaceName`.
	///
	/// Used by: Mountain (`WindServiceHandlers/DispatchMatch.rs`), Wind
	/// (`workspaces`).
	pub const Workspaces_On_Did_Change_Workspace_Name: &str =
		"workspaces:onDidChangeWorkspaceName";

	/// Wire method `workspaces:removeFolder`.
	///
	/// Used by: Mountain (`WindServiceHandlers/?`), Wind (`workspaces`).
	pub const Workspaces_Remove_Folder: &str = "workspaces:removeFolder";

	/// Wire method `workspaces:removeRecentlyOpened`.
	///
	/// Used by: Mountain
	/// (`WindServiceHandlers/Workspaces/WorkSpacesRouter.rs`), Wind
	/// (`workspaces`).
	pub const Workspaces_Remove_Recently_Opened: &str =
		"workspaces:removeRecentlyOpened";

	/// Wire method `workspaces:removeWorkSpaceFolders`.
	///
	/// Used by: Mountain (`WindServiceHandlers/?`), Wind (`workspaces`).
	pub const Workspaces_Remove_Work_Space_Folders: &str =
		"workspaces:removeWorkSpaceFolders";

	// ---- auth ----

	/// Wire method `auth:createSession`.
	///
	/// Used by: Mountain (`WindServiceHandlers/DispatchMatch.rs`), Wind
	/// (`auth`).
	pub const Auth_Create_Session: &str = "auth:createSession";

	/// Wire method `auth:getSessions`.
	///
	/// Used by: Mountain (`WindServiceHandlers/DispatchMatch.rs`), Wind
	/// (`auth`).
	pub const Auth_Get_Sessions: &str = "auth:getSessions";

	/// Wire method `auth:removeSession`.
	///
	/// Used by: Mountain (`WindServiceHandlers/DispatchMatch.rs`), Wind
	/// (`auth`).
	pub const Auth_Remove_Session: &str = "auth:removeSession";

	/// Wire method `auth:validateToken`.
	///
	/// Used by: Mountain (`WindServiceHandlers/DispatchMatch.rs`), Wind
	/// (`auth`).
	pub const Auth_Validate_Token: &str = "auth:validateToken";

	// ---- browserView ----

	/// Wire method `browserView:closeDevTools`.
	///
	/// Used by: Mountain (`WindServiceHandlers/DispatchMatch.rs`), Wind
	/// (`browserView`).
	pub const Browser_View_Close_Dev_Tools: &str = "browserView:closeDevTools";

	/// Wire method `browserView:getBrowserViews`.
	///
	/// Used by: Mountain (`WindServiceHandlers/DispatchMatch.rs`), Wind
	/// (`browserView`).
	pub const Browser_View_Get_Browser_Views: &str =
		"browserView:getBrowserViews";

	/// Wire method `browserView:openDevTools`.
	///
	/// Used by: Mountain (`WindServiceHandlers/DispatchMatch.rs`), Wind
	/// (`browserView`).
	pub const Browser_View_Open_Dev_Tools: &str = "browserView:openDevTools";

	/// Wire method `browserView:updateConfiguration`.
	///
	/// Used by: Mountain (`WindServiceHandlers/DispatchMatch.rs`), Wind
	/// (`browserView`).
	pub const Browser_View_Update_Configuration: &str =
		"browserView:updateConfiguration";

	/// Wire method `browserView:updateKeybindings`.
	///
	/// Used by: Mountain (`WindServiceHandlers/DispatchMatch.rs`), Wind
	/// (`browserView`).
	pub const Browser_View_Update_Keybindings: &str =
		"browserView:updateKeybindings";

	/// Wire method `browserView:updateTheme`.
	///
	/// Used by: Mountain (`WindServiceHandlers/DispatchMatch.rs`), Wind
	/// (`browserView`).
	pub const Browser_View_Update_Theme: &str = "browserView:updateTheme";

	// ---- cocoon ----

	/// Wire method `cocoon:extensionHostMessage`.
	///
	/// Used by: Mountain (`WindServiceHandlers/DispatchMatch.rs`), Wind
	/// (`cocoon`).
	pub const Cocoon_Extension_Host_Message: &str =
		"cocoon:extensionHostMessage";

	// ---- commands ----

	/// Wire method `commands:execute`.
	///
	/// Used by: Mountain (`WindServiceHandlers/DispatchMatch.rs`), Wind
	/// (`commands`).
	pub const Commands_Execute: &str = "commands:execute";

	/// Wire method `commands:executeCommand`.
	///
	/// Used by: Mountain (`WindServiceHandlers/DispatchMatch.rs`), Wind
	/// (`commands`).
	pub const Commands_Execute_Command: &str = "commands:executeCommand";

	/// Wire method `commands:getAll`.
	///
	/// Used by: Mountain (`WindServiceHandlers/DispatchMatch.rs`), Wind
	/// (`commands`).
	pub const Commands_Get_All: &str = "commands:getAll";

	/// Wire method `commands:getCommands`.
	///
	/// Used by: Mountain (`WindServiceHandlers/DispatchMatch.rs`), Wind
	/// (`commands`).
	pub const Commands_Get_Commands: &str = "commands:getCommands";

	/// Wire method `commands:onDidExecuteCommand`.
	///
	/// Used by: Mountain (`WindServiceHandlers/DispatchMatch.rs`), Wind
	/// (`commands`).
	pub const Commands_On_Did_Execute_Command: &str =
		"commands:onDidExecuteCommand";

	/// Wire method `commands:onDidRegisterCommand`.
	///
	/// Used by: Mountain (`WindServiceHandlers/DispatchMatch.rs`), Wind
	/// (`commands`).
	pub const Commands_On_Did_Register_Command: &str =
		"commands:onDidRegisterCommand";

	/// Wire method `commands:registerCommand`.
	///
	/// Used by: Mountain (`WindServiceHandlers/DispatchMatch.rs`), Wind
	/// (`commands`).
	pub const Commands_Register_Command: &str = "commands:registerCommand";

	/// Wire method `commands:unregisterCommand`.
	///
	/// Used by: Mountain (`WindServiceHandlers/DispatchMatch.rs`), Wind
	/// (`commands`).
	pub const Commands_Unregister_Command: &str = "commands:unregisterCommand";

	// ---- configuration ----

	/// Wire method `configuration:get`.
	///
	/// Used by: Mountain (`WindServiceHandlers/DispatchMatch.rs`), Wind
	/// (`configuration`).
	pub const Configuration_Get: &str = "configuration:get";

	/// Wire method `configuration:getValue`.
	///
	/// Used by: Mountain (`WindServiceHandlers/DispatchMatch.rs`), Wind
	/// (`configuration`).
	pub const Configuration_Get_Value: &str = "configuration:getValue";

	/// Wire method `configuration:inspect`.
	///
	/// Used by: Mountain (`WindServiceHandlers/DispatchMatch.rs`), Wind
	/// (`configuration`).
	pub const Configuration_Inspect: &str = "configuration:inspect";

	/// Wire method `configuration:lookup`.
	///
	/// Used by: Mountain (`WindServiceHandlers/DispatchMatch.rs`), Wind
	/// (`configuration`).
	pub const Configuration_Lookup: &str = "configuration:lookup";

	/// Wire method `configuration:onDidChange`.
	///
	/// Used by: Mountain (`WindServiceHandlers/DispatchMatch.rs`), Wind
	/// (`configuration`).
	pub const Configuration_On_Did_Change: &str = "configuration:onDidChange";

	/// Wire method `configuration:update`.
	///
	/// Used by: Mountain (`WindServiceHandlers/DispatchMatch.rs`), Wind
	/// (`configuration`).
	pub const Configuration_Update: &str = "configuration:update";

	/// Wire method `configuration:updateValue`.
	///
	/// Used by: Mountain (`WindServiceHandlers/DispatchMatch.rs`), Wind
	/// (`configuration`).
	pub const Configuration_Update_Value: &str = "configuration:updateValue";

	// ---- debug ----

	/// Wire method `debug:addBreakpoints`.
	///
	/// Used by: Mountain (`WindServiceHandlers/Debug.rs`), Wind (`debug`).
	pub const Debug_Add_Breakpoints: &str = "debug:addBreakpoints";

	/// Wire method `debug:asDebugSourceUri`.
	///
	/// Used by: Mountain
	/// (`WindServiceHandlers/SourceControl/Debug/route.rs`), Grove
	/// (`CommandSurface/DebugNamespace`).
	pub const Debug_As_Debug_Source_URI: &str = "debug:asDebugSourceUri";

	/// Wire method `debug:getBreakpoints`.
	///
	/// Used by: Mountain (`WindServiceHandlers/Debug.rs`), Wind (`debug`).
	pub const Debug_Get_Breakpoints: &str = "debug:getBreakpoints";

	/// Wire method `debug:getSessions`.
	///
	/// Used by: Mountain (`WindServiceHandlers/Debug.rs`), Wind (`debug`).
	pub const Debug_Get_Sessions: &str = "debug:getSessions";

	/// Wire method `debug:removeBreakpoints`.
	///
	/// Used by: Mountain (`WindServiceHandlers/Debug.rs`), Wind (`debug`).
	pub const Debug_Remove_Breakpoints: &str = "debug:removeBreakpoints";

	/// Wire method `debug:startDebugging`.
	///
	/// Used by: Mountain (`WindServiceHandlers/Debug.rs`), Wind (`debug`).
	pub const Debug_Start_Debugging: &str = "debug:startDebugging";

	/// Wire method `debug:stopDebugging`.
	///
	/// Used by: Mountain (`WindServiceHandlers/Debug.rs`), Wind (`debug`).
	pub const Debug_Stop_Debugging: &str = "debug:stopDebugging";

	// ---- decorations ----

	/// Wire method `decorations:clear`.
	///
	/// Used by: Mountain (`WindServiceHandlers/DispatchMatch.rs`), Wind
	/// (`decorations`).
	pub const Decorations_Clear: &str = "decorations:clear";

	/// Wire method `decorations:get`.
	///
	/// Used by: Mountain (`WindServiceHandlers/DispatchMatch.rs`), Wind
	/// (`decorations`).
	pub const Decorations_Get: &str = "decorations:get";

	/// Wire method `decorations:getMany`.
	///
	/// Used by: Mountain (`WindServiceHandlers/DispatchMatch.rs`), Wind
	/// (`decorations`).
	pub const Decorations_Get_Many: &str = "decorations:getMany";

	/// Wire method `decorations:set`.
	///
	/// Used by: Mountain (`WindServiceHandlers/DispatchMatch.rs`), Wind
	/// (`decorations`).
	pub const Decorations_Set: &str = "decorations:set";

	// ---- diagnostic ----

	/// Wire method `diagnostic:getBootMarks`.
	///
	/// Used by: Mountain (`WindServiceHandlers/DispatchMatch.rs`), Wind
	/// (`diagnostic`).
	pub const Diagnostic_Get_Boot_Marks: &str = "diagnostic:getBootMarks";

	// ---- editor ----

	/// Wire method `editor:revealRange`.
	///
	/// Used by: Mountain (`WindServiceHandlers/DispatchMatch.rs`), Wind
	/// (`editor`).
	pub const Editor_Reveal_Range: &str = "editor:revealRange";

	// ---- encryption ----

	/// Wire method `encryption:decrypt`.
	///
	/// Used by: Mountain (`WindServiceHandlers/DispatchMatch.rs`), Wind
	/// (`encryption`).
	pub const Encryption_Decrypt: &str = "encryption:decrypt";

	/// Wire method `encryption:encrypt`.
	///
	/// Used by: Mountain (`WindServiceHandlers/DispatchMatch.rs`), Wind
	/// (`encryption`).
	pub const Encryption_Encrypt: &str = "encryption:encrypt";

	// ---- env ----

	/// Wire method `env:asExternalUri`.
	///
	/// Used by: Mountain (`WindServiceHandlers/DispatchMatch.rs`), Wind
	/// (`env`).
	pub const Env_As_External_URI: &str = "env:asExternalUri";

	/// Wire method `env:resolveExternalUri`.
	///
	/// Used by: Mountain (`WindServiceHandlers/DispatchMatch.rs`), Wind
	/// (`env`).
	pub const Env_Resolve_External_URI: &str = "env:resolveExternalUri";

	// ---- environment ----

	/// Wire method `environment:get`.
	///
	/// Used by: Mountain (`WindServiceHandlers/DispatchMatch.rs`), Wind
	/// (`environment`).
	pub const Environment_Get: &str = "environment:get";

	// ---- extensionHostStarter ----

	/// Wire method `extensionHostStarter:createExtensionHost`.
	///
	/// Used by: Mountain
	/// (`WindServiceHandlers/ExtensionHost/ExtensionHostRouter.rs`), Wind
	/// (`extensionHostStarter`).
	pub const Extension_Host_Starter_Create_Extension_Host: &str =
		"extensionHostStarter:createExtensionHost";

	/// Wire method `extensionHostStarter:getExitInfo`.
	///
	/// Used by: Mountain
	/// (`WindServiceHandlers/ExtensionHost/ExtensionHostRouter.rs`), Wind
	/// (`extensionHostStarter`).
	pub const Extension_Host_Starter_Get_Exit_Info: &str =
		"extensionHostStarter:getExitInfo";

	/// Wire method `extensionHostStarter:kill`.
	///
	/// Used by: Mountain
	/// (`WindServiceHandlers/ExtensionHost/ExtensionHostRouter.rs`), Wind
	/// (`extensionHostStarter`).
	pub const Extension_Host_Starter_Kill: &str = "extensionHostStarter:kill";

	/// Wire method `extensionHostStarter:start`.
	///
	/// Used by: Mountain
	/// (`WindServiceHandlers/ExtensionHost/ExtensionHostRouter.rs`), Wind
	/// (`extensionHostStarter`).
	pub const Extension_Host_Starter_Start: &str = "extensionHostStarter:start";

	/// Wire method `extensionHostStarter:waitForExit`.
	///
	/// Used by: Mountain
	/// (`WindServiceHandlers/ExtensionHost/ExtensionHostRouter.rs`), Wind
	/// (`extensionHostStarter`).
	pub const Extension_Host_Starter_Wait_For_Exit: &str =
		"extensionHostStarter:waitForExit";

	// ---- extensionhostdebugservice ----

	/// Wire method `extensionhostdebugservice:attachSession`.
	///
	/// Used by: Mountain
	/// (`WindServiceHandlers/ExtensionHost/ExtensionHostRouter.rs`), Wind
	/// (`extensionhostdebugservice`).
	pub const Extensionhostdebugservice_Attach_Session: &str =
		"extensionhostdebugservice:attachSession";

	/// Wire method `extensionhostdebugservice:close`.
	///
	/// Used by: Mountain
	/// (`WindServiceHandlers/ExtensionHost/ExtensionHostRouter.rs`), Wind
	/// (`extensionhostdebugservice`).
	pub const Extensionhostdebugservice_Close: &str =
		"extensionhostdebugservice:close";

	/// Wire method `extensionhostdebugservice:reload`.
	///
	/// Used by: Mountain
	/// (`WindServiceHandlers/ExtensionHost/DebugServiceReload.rs`), Wind
	/// (`extensionhostdebugservice`).
	pub const Extensionhostdebugservice_Reload: &str =
		"extensionhostdebugservice:reload";

	/// Wire method `extensionhostdebugservice:terminateSession`.
	///
	/// Used by: Mountain
	/// (`WindServiceHandlers/ExtensionHost/ExtensionHostRouter.rs`), Wind
	/// (`extensionhostdebugservice`).
	pub const Extensionhostdebugservice_Terminate_Session: &str =
		"extensionhostdebugservice:terminateSession";

	// ---- extensionLock ----

	/// Wire method `extensionLock:acquire`.
	///
	/// Used by: Mountain (`WindServiceHandlers/ExtensionLock/Acquire.rs`),
	/// Wind (`extensionLock`).
	pub const Extension_Lock_Acquire: &str = "extensionLock:acquire";

	/// Wire method `extensionLock:release`.
	///
	/// Used by: Mountain (`WindServiceHandlers/ExtensionLock/Release.rs`),
	/// Wind (`extensionLock`).
	pub const Extension_Lock_Release: &str = "extensionLock:release";

	// ---- file ----

	/// Wire method `file:cloneFile`.
	///
	/// Used by: Mountain (`WindServiceHandlers/DispatchMatch.rs`), Wind
	/// (`file`).
	pub const File_Clone_File: &str = "file:cloneFile";

	/// Wire method `file:close`.
	///
	/// Used by: Mountain (`WindServiceHandlers/DispatchMatch.rs`), Wind
	/// (`file`).
	pub const File_Close: &str = "file:close";

	/// Wire method `file:copy`.
	///
	/// Used by: Mountain (`WindServiceHandlers/DispatchMatch.rs`), Wind
	/// (`file`).
	pub const File_Copy: &str = "file:copy";

	/// Wire method `file:delete`.
	///
	/// Used by: Mountain (`WindServiceHandlers/DispatchMatch.rs`), Wind
	/// (`file`).
	pub const File_Delete: &str = "file:delete";

	/// Wire method `file:exists`.
	///
	/// Used by: Mountain (`WindServiceHandlers/DispatchMatch.rs`), Wind
	/// (`file`).
	pub const File_Exists: &str = "file:exists";

	/// Wire method `file:mkdir`.
	///
	/// Used by: Mountain (`WindServiceHandlers/DispatchMatch.rs`), Wind
	/// (`file`).
	pub const File_Mkdir: &str = "file:mkdir";

	/// Wire method `file:move`.
	///
	/// Used by: Mountain (`WindServiceHandlers/DispatchMatch.rs`), Wind
	/// (`file`).
	pub const File_Move: &str = "file:move";

	/// Wire method `file:open`.
	///
	/// Used by: Mountain (`WindServiceHandlers/DispatchMatch.rs`), Wind
	/// (`file`).
	pub const File_Open: &str = "file:open";

	/// Wire method `file:read`.
	///
	/// Used by: Mountain (`WindServiceHandlers/DispatchMatch.rs`), Wind
	/// (`file`).
	pub const File_Read: &str = "file:read";

	/// Wire method `file:readBinary`.
	///
	/// Used by: Mountain (`WindServiceHandlers/DispatchMatch.rs`), Wind
	/// (`file`).
	pub const File_Read_Binary: &str = "file:readBinary";

	/// Wire method `file:readFile`.
	///
	/// Used by: Mountain (`WindServiceHandlers/DispatchMatch.rs`), Wind
	/// (`file`).
	pub const File_Read_File: &str = "file:readFile";

	/// Wire method `file:readdir`.
	///
	/// Used by: Mountain (`WindServiceHandlers/DispatchMatch.rs`), Wind
	/// (`file`).
	pub const File_Readdir: &str = "file:readdir";

	/// Wire method `file:realpath`.
	///
	/// Used by: Mountain (`WindServiceHandlers/DispatchMatch.rs`), Wind
	/// (`file`).
	pub const File_Realpath: &str = "file:realpath";

	/// Wire method `file:rename`.
	///
	/// Used by: Mountain (`WindServiceHandlers/DispatchMatch.rs`), Wind
	/// (`file`).
	pub const File_Rename: &str = "file:rename";

	/// Wire method `file:stat`.
	///
	/// Used by: Mountain (`WindServiceHandlers/DispatchMatch.rs`), Wind
	/// (`file`).
	pub const File_Stat: &str = "file:stat";

	/// Wire method `file:unwatch`.
	///
	/// Used by: Mountain (`WindServiceHandlers/DispatchMatch.rs`), Wind
	/// (`file`).
	pub const File_Unwatch: &str = "file:unwatch";

	/// Wire method `file:watch`.
	///
	/// Used by: Mountain (`WindServiceHandlers/DispatchMatch.rs`), Wind
	/// (`file`).
	pub const File_Watch: &str = "file:watch";

	/// Wire method `file:write`.
	///
	/// Used by: Mountain (`WindServiceHandlers/DispatchMatch.rs`), Wind
	/// (`file`).
	pub const File_Write: &str = "file:write";

	/// Wire method `file:writeBinary`.
	///
	/// Used by: Mountain (`WindServiceHandlers/DispatchMatch.rs`), Wind
	/// (`file`).
	pub const File_Write_Binary: &str = "file:writeBinary";

	/// Wire method `file:writeFile`.
	///
	/// Used by: Mountain (`WindServiceHandlers/DispatchMatch.rs`), Wind
	/// (`file`).
	pub const File_Write_File: &str = "file:writeFile";

	// ---- fileManagedSettings ----

	/// Wire method `fileManagedSettings:getManagedSettings`.
	///
	/// Used by: Mountain
	/// (`WindServiceHandlers/ManagedSettings/FileGetManaged.rs`), Wind
	/// (`fileManagedSettings`).
	pub const File_Managed_Settings_Get_Managed_Settings: &str =
		"fileManagedSettings:getManagedSettings";

	/// Wire method `fileManagedSettings:getRawManagedSettings`.
	///
	/// Used by: Mountain
	/// (`WindServiceHandlers/ManagedSettings/FileGetRaw.rs`), Wind
	/// (`fileManagedSettings`).
	pub const File_Managed_Settings_Get_Raw_Managed_Settings: &str =
		"fileManagedSettings:getRawManagedSettings";

	// ---- keybinding ----

	/// Wire method `keybinding:add`.
	///
	/// Used by: Mountain (`WindServiceHandlers/Keybinding.rs`), Wind
	/// (`keybinding`).
	pub const Keybinding_Add: &str = "keybinding:add";

	/// Wire method `keybinding:evaluateWhen`.
	///
	/// Used by: Mountain (`WindServiceHandlers/Keybinding.rs`), Wind
	/// (`keybinding`).
	pub const Keybinding_Evaluate_When: &str = "keybinding:evaluateWhen";

	/// Wire method `keybinding:getAll`.
	///
	/// Used by: Mountain (`WindServiceHandlers/Keybinding.rs`), Wind
	/// (`keybinding`).
	pub const Keybinding_Get_All: &str = "keybinding:getAll";

	/// Wire method `keybinding:lookup`.
	///
	/// Used by: Mountain (`WindServiceHandlers/Keybinding.rs`), Wind
	/// (`keybinding`).
	pub const Keybinding_Lookup: &str = "keybinding:lookup";

	/// Wire method `keybinding:remove`.
	///
	/// Used by: Mountain (`WindServiceHandlers/Keybinding.rs`), Wind
	/// (`keybinding`).
	pub const Keybinding_Remove: &str = "keybinding:remove";

	/// Wire method `keybinding:resolve`.
	///
	/// Used by: Mountain (`WindServiceHandlers/Keybinding.rs`), Wind
	/// (`keybinding`).
	pub const Keybinding_Resolve: &str = "keybinding:resolve";

	// ---- language ----

	/// Wire method `language:cancelRequest`.
	///
	/// Used by: Mountain (`WindServiceHandlers/DispatchMatch.rs`), Wind
	/// (`language`).
	pub const Language_Cancel_Request: &str = "language:cancelRequest";

	/// Wire method `language:getLanguages`.
	///
	/// Used by: Mountain (`WindServiceHandlers/DispatchMatch.rs`), Wind
	/// (`language`).
	pub const Language_Get_Languages: &str = "language:getLanguages";

	/// Wire method `language:prepareCallHierarchy`.
	///
	/// Used by: Mountain (`WindServiceHandlers/DispatchMatch.rs`), Wind
	/// (`language`).
	pub const Language_Prepare_Call_Hierarchy: &str =
		"language:prepareCallHierarchy";

	/// Wire method `language:prepareTypeHierarchy`.
	///
	/// Used by: Mountain (`WindServiceHandlers/DispatchMatch.rs`), Wind
	/// (`language`).
	pub const Language_Prepare_Type_Hierarchy: &str =
		"language:prepareTypeHierarchy";

	/// Wire method `language:provideCallHierarchyIncomingCalls`.
	///
	/// Used by: Mountain (`WindServiceHandlers/DispatchMatch.rs`), Wind
	/// (`language`).
	pub const Language_Provide_Call_Hierarchy_Incoming_Calls: &str =
		"language:provideCallHierarchyIncomingCalls";

	/// Wire method `language:provideCallHierarchyOutgoingCalls`.
	///
	/// Used by: Mountain (`WindServiceHandlers/DispatchMatch.rs`), Wind
	/// (`language`).
	pub const Language_Provide_Call_Hierarchy_Outgoing_Calls: &str =
		"language:provideCallHierarchyOutgoingCalls";

	/// Wire method `language:provideInlineCompletions`.
	///
	/// Used by: Mountain (`WindServiceHandlers/DispatchMatch.rs`), Wind
	/// (`language`).
	pub const Language_Provide_Inline_Completions: &str =
		"language:provideInlineCompletions";

	/// Wire method `language:provideLinkedEditingRanges`.
	///
	/// Used by: Mountain (`WindServiceHandlers/DispatchMatch.rs`), Wind
	/// (`language`).
	pub const Language_Provide_Linked_Editing_Ranges: &str =
		"language:provideLinkedEditingRanges";

	/// Wire method `language:provideTypeHierarchySubtypes`.
	///
	/// Used by: Mountain (`WindServiceHandlers/DispatchMatch.rs`), Wind
	/// (`language`).
	pub const Language_Provide_Type_Hierarchy_Subtypes: &str =
		"language:provideTypeHierarchySubtypes";

	/// Wire method `language:provideTypeHierarchySupertypes`.
	///
	/// Used by: Mountain (`WindServiceHandlers/DispatchMatch.rs`), Wind
	/// (`language`).
	pub const Language_Provide_Type_Hierarchy_Supertypes: &str =
		"language:provideTypeHierarchySupertypes";

	// ---- languages ----

	/// Wire method `languages:getAll`.
	///
	/// Used by: Mountain (`WindServiceHandlers/DispatchMatch.rs`), Wind
	/// (`languages`).
	pub const Languages_Get_All: &str = "languages:getAll";

	/// Wire method `languages:getEncodedLanguageId`.
	///
	/// Used by: Mountain (`WindServiceHandlers/DispatchMatch.rs`), Wind
	/// (`languages`).
	pub const Languages_Get_Encoded_Language_ID: &str =
		"languages:getEncodedLanguageId";

	/// Wire method `languages:getLanguages`.
	///
	/// Used by: Mountain (`WindServiceHandlers/DispatchMatch.rs`), Wind
	/// (`languages`).
	pub const Languages_Get_Languages: &str = "languages:getLanguages";

	// ---- localPty ----

	/// Wire method `localPty:acceptDetachInstanceReply`.
	///
	/// Used by: Mountain
	/// (`WindServiceHandlers/Native/Terminal/TerminalRouter.rs`), Wind
	/// (`localPty`).
	pub const Local_PTY_Accept_Detach_Instance_Reply: &str =
		"localPty:acceptDetachInstanceReply";

	/// Wire method `localPty:acknowledgeDataEvent`.
	///
	/// Used by: Mountain (`WindServiceHandlers/Terminal/TerminalRouter.rs`),
	/// Wind (`localPty`).
	pub const Local_PTY_Acknowledge_Data_Event: &str =
		"localPty:acknowledgeDataEvent";

	/// Wire method `localPty:attachToProcess`.
	///
	/// Used by: Mountain (`WindServiceHandlers/Terminal/TerminalRouter.rs`),
	/// Wind (`localPty`).
	pub const Local_PTY_Attach_To_Process: &str = "localPty:attachToProcess";

	/// Wire method `localPty:clearBuffer`.
	///
	/// Used by: Mountain
	/// (`WindServiceHandlers/Native/Terminal/TerminalRouter.rs`), Wind
	/// (`localPty`).
	pub const Local_PTY_Clear_Buffer: &str = "localPty:clearBuffer";

	/// Wire method `localPty:createProcess`.
	///
	/// Used by: Mountain (`WindServiceHandlers/Terminal/TerminalRouter.rs`),
	/// Wind (`localPty`).
	pub const Local_PTY_Create_Process: &str = "localPty:createProcess";

	/// Wire method `localPty:detachFromProcess`.
	///
	/// Used by: Mountain (`WindServiceHandlers/Terminal/TerminalRouter.rs`),
	/// Wind (`localPty`).
	pub const Local_PTY_Detach_From_Process: &str =
		"localPty:detachFromProcess";

	/// Wire method `localPty:dispose`.
	///
	/// Used by: Mountain (`WindServiceHandlers/Terminal/TerminalRouter.rs`),
	/// Wind (`localPty`).
	pub const Local_PTY_Dispose: &str = "localPty:dispose";

	/// Wire method `localPty:freePortKillProcess`.
	///
	/// Used by: Mountain (`WindServiceHandlers/Terminal/TerminalRouter.rs`),
	/// Wind (`localPty`).
	pub const Local_PTY_Free_Port_Kill_Process: &str =
		"localPty:freePortKillProcess";

	/// Wire method `localPty:getBackendOS`.
	///
	/// Used by: Mountain (`WindServiceHandlers/Terminal/TerminalRouter.rs`),
	/// Wind (`localPty`).
	pub const Local_PTY_Get_Backend_OS: &str = "localPty:getBackendOS";

	/// Wire method `localPty:getCwd`.
	///
	/// Used by: Mountain
	/// (`WindServiceHandlers/Native/Terminal/TerminalRouter.rs`), Wind
	/// (`localPty`).
	pub const Local_PTY_Get_CWD: &str = "localPty:getCwd";

	/// Wire method `localPty:getDefaultSystemShell`.
	///
	/// Used by: Mountain (`WindServiceHandlers/Terminal/TerminalRouter.rs`),
	/// Wind (`localPty`).
	pub const Local_PTY_Get_Default_System_Shell: &str =
		"localPty:getDefaultSystemShell";

	/// Wire method `localPty:getEnvironment`.
	///
	/// Used by: Mountain (`WindServiceHandlers/Terminal/TerminalRouter.rs`),
	/// Wind (`localPty`).
	pub const Local_PTY_Get_Environment: &str = "localPty:getEnvironment";

	/// Wire method `localPty:getInitialCwd`.
	///
	/// Used by: Mountain
	/// (`WindServiceHandlers/Native/Terminal/TerminalRouter.rs`), Wind
	/// (`localPty`).
	pub const Local_PTY_Get_Initial_CWD: &str = "localPty:getInitialCwd";

	/// Wire method `localPty:getLatency`.
	///
	/// Used by: Mountain (`WindServiceHandlers/Terminal/TerminalRouter.rs`),
	/// Wind (`localPty`).
	pub const Local_PTY_Get_Latency: &str = "localPty:getLatency";

	/// Wire method `localPty:getPerformanceMarks`.
	///
	/// Used by: Mountain (`WindServiceHandlers/Terminal/TerminalRouter.rs`),
	/// Wind (`localPty`).
	pub const Local_PTY_Get_Performance_Marks: &str =
		"localPty:getPerformanceMarks";

	/// Wire method `localPty:getProfiles`.
	///
	/// Used by: Mountain (`WindServiceHandlers/Terminal/TerminalRouter.rs`),
	/// Wind (`localPty`).
	pub const Local_PTY_Get_Profiles: &str = "localPty:getProfiles";

	/// Wire method `localPty:getRevivedPtyNewId`.
	///
	/// Used by: Mountain (`WindServiceHandlers/Terminal/TerminalRouter.rs`),
	/// Wind (`localPty`).
	pub const Local_PTY_Get_Revived_PTY_New_ID: &str =
		"localPty:getRevivedPtyNewId";

	/// Wire method `localPty:getTerminalLayoutInfo`.
	///
	/// Used by: Mountain (`WindServiceHandlers/Terminal/TerminalRouter.rs`),
	/// Wind (`localPty`).
	pub const Local_PTY_Get_Terminal_Layout_Info: &str =
		"localPty:getTerminalLayoutInfo";

	/// Wire method `localPty:getWslPath`.
	///
	/// Used by: Mountain
	/// (`WindServiceHandlers/Native/Terminal/TerminalRouter.rs`), Wind
	/// (`localPty`).
	pub const Local_PTY_Get_WSL_Path: &str = "localPty:getWslPath";

	/// Wire method `localPty:input`.
	///
	/// Used by: Mountain (`WindServiceHandlers/Terminal/TerminalRouter.rs`),
	/// Wind (`localPty`).
	pub const Local_PTY_Input: &str = "localPty:input";

	/// Wire method `localPty:installAutoReply`.
	///
	/// Used by: Mountain (`WindServiceHandlers/Terminal/TerminalRouter.rs`),
	/// Wind (`localPty`).
	pub const Local_PTY_Install_Auto_Reply: &str = "localPty:installAutoReply";

	/// Wire method `localPty:listProcesses`.
	///
	/// Used by: Mountain (`WindServiceHandlers/Terminal/TerminalRouter.rs`),
	/// Wind (`localPty`).
	pub const Local_PTY_List_Processes: &str = "localPty:listProcesses";

	/// Wire method `localPty:orphanQuestionReply`.
	///
	/// Used by: Mountain (`WindServiceHandlers/Terminal/TerminalRouter.rs`),
	/// Wind (`localPty`).
	pub const Local_PTY_Orphan_Question_Reply: &str =
		"localPty:orphanQuestionReply";

	/// Wire method `localPty:processBinary`.
	///
	/// Used by: Mountain (`WindServiceHandlers/Terminal/TerminalRouter.rs`),
	/// Wind (`localPty`).
	pub const Local_PTY_Process_Binary: &str = "localPty:processBinary";

	/// Wire method `localPty:reduceConnectionGraceTime`.
	///
	/// Used by: Mountain (`WindServiceHandlers/Terminal/TerminalRouter.rs`),
	/// Wind (`localPty`).
	pub const Local_PTY_Reduce_Connection_Grace_Time: &str =
		"localPty:reduceConnectionGraceTime";

	/// Wire method `localPty:refreshProperty`.
	///
	/// Used by: Mountain (`WindServiceHandlers/Terminal/TerminalRouter.rs`),
	/// Wind (`localPty`).
	pub const Local_PTY_Refresh_Property: &str = "localPty:refreshProperty";

	/// Wire method `localPty:requestDetachInstance`.
	///
	/// Used by: Mountain
	/// (`WindServiceHandlers/Native/Terminal/TerminalRouter.rs`), Wind
	/// (`localPty`).
	pub const Local_PTY_Request_Detach_Instance: &str =
		"localPty:requestDetachInstance";

	/// Wire method `localPty:resize`.
	///
	/// Used by: Mountain (`WindServiceHandlers/Terminal/TerminalRouter.rs`),
	/// Wind (`localPty`).
	pub const Local_PTY_Resize: &str = "localPty:resize";

	/// Wire method `localPty:reviveTerminalProcesses`.
	///
	/// Used by: Mountain (`WindServiceHandlers/Terminal/TerminalRouter.rs`),
	/// Wind (`localPty`).
	pub const Local_PTY_Revive_Terminal_Processes: &str =
		"localPty:reviveTerminalProcesses";

	/// Wire method `localPty:sendSignal`.
	///
	/// Used by: Mountain
	/// (`WindServiceHandlers/Native/Terminal/TerminalRouter.rs`), Wind
	/// (`localPty`).
	pub const Local_PTY_Send_Signal: &str = "localPty:sendSignal";

	/// Wire method `localPty:serializeTerminalState`.
	///
	/// Used by: Mountain (`WindServiceHandlers/Terminal/TerminalRouter.rs`),
	/// Wind (`localPty`).
	pub const Local_PTY_Serialize_Terminal_State: &str =
		"localPty:serializeTerminalState";

	/// Wire method `localPty:setActive`.
	///
	/// Used by: Mountain (`WindServiceHandlers/Terminal/TerminalRouter.rs`),
	/// Wind (`localPty`).
	pub const Local_PTY_Set_Active: &str = "localPty:setActive";

	/// Wire method `localPty:setCwd`.
	///
	/// Used by: Mountain (`WindServiceHandlers/Terminal/TerminalRouter.rs`),
	/// Wind (`localPty`).
	pub const Local_PTY_Set_CWD: &str = "localPty:setCwd";

	/// Wire method `localPty:setInteracted`.
	///
	/// Used by: Mountain (`WindServiceHandlers/Terminal/TerminalRouter.rs`),
	/// Wind (`localPty`).
	pub const Local_PTY_Set_Interacted: &str = "localPty:setInteracted";

	/// Wire method `localPty:setNextCommandId`.
	///
	/// Used by: Mountain
	/// (`WindServiceHandlers/Native/Terminal/TerminalRouter.rs`), Wind
	/// (`localPty`).
	pub const Local_PTY_Set_Next_Command_ID: &str = "localPty:setNextCommandId";

	/// Wire method `localPty:setParentWindow`.
	///
	/// Used by: Mountain
	/// (`WindServiceHandlers/Native/Terminal/TerminalRouter.rs`), Wind
	/// (`localPty`).
	pub const Local_PTY_Set_Parent_Window: &str = "localPty:setParentWindow";

	/// Wire method `localPty:setShellIntegrationActive`.
	///
	/// Used by: Mountain (`WindServiceHandlers/Terminal/TerminalRouter.rs`),
	/// Wind (`localPty`).
	pub const Local_PTY_Set_Shell_Integration_Active: &str =
		"localPty:setShellIntegrationActive";

	/// Wire method `localPty:setTerminalLayoutInfo`.
	///
	/// Used by: Mountain (`WindServiceHandlers/Terminal/TerminalRouter.rs`),
	/// Wind (`localPty`).
	pub const Local_PTY_Set_Terminal_Layout_Info: &str =
		"localPty:setTerminalLayoutInfo";

	/// Wire method `localPty:setUnicodeVersion`.
	///
	/// Used by: Mountain
	/// (`WindServiceHandlers/Native/Terminal/TerminalRouter.rs`), Wind
	/// (`localPty`).
	pub const Local_PTY_Set_Unicode_Version: &str =
		"localPty:setUnicodeVersion";

	/// Wire method `localPty:shellExecutionEnd`.
	///
	/// Used by: Mountain (`WindServiceHandlers/Terminal/TerminalRouter.rs`),
	/// Wind (`localPty`).
	pub const Local_PTY_Shell_Execution_End: &str =
		"localPty:shellExecutionEnd";

	/// Wire method `localPty:shellExecutionStart`.
	///
	/// Used by: Mountain (`WindServiceHandlers/Terminal/TerminalRouter.rs`),
	/// Wind (`localPty`).
	pub const Local_PTY_Shell_Execution_Start: &str =
		"localPty:shellExecutionStart";

	/// Wire method `localPty:shutdown`.
	///
	/// Used by: Mountain (`WindServiceHandlers/Terminal/TerminalRouter.rs`),
	/// Wind (`localPty`).
	pub const Local_PTY_Shutdown: &str = "localPty:shutdown";

	/// Wire method `localPty:shutdownAll`.
	///
	/// Used by: Mountain
	/// (`WindServiceHandlers/Native/Terminal/TerminalRouter.rs`), Wind
	/// (`localPty`).
	pub const Local_PTY_Shutdown_All: &str = "localPty:shutdownAll";

	/// Wire method `localPty:spawn`.
	///
	/// Used by: Mountain (`WindServiceHandlers/Terminal/TerminalRouter.rs`),
	/// Wind (`localPty`).
	pub const Local_PTY_Spawn: &str = "localPty:spawn";

	/// Wire method `localPty:start`.
	///
	/// Used by: Mountain (`WindServiceHandlers/Terminal/TerminalRouter.rs`),
	/// Wind (`localPty`).
	pub const Local_PTY_Start: &str = "localPty:start";

	/// Wire method `localPty:uninstallAllAutoReplies`.
	///
	/// Used by: Mountain (`WindServiceHandlers/Terminal/TerminalRouter.rs`),
	/// Wind (`localPty`).
	pub const Local_PTY_Uninstall_All_Auto_Replies: &str =
		"localPty:uninstallAllAutoReplies";

	/// Wire method `localPty:updateIcon`.
	///
	/// Used by: Mountain (`WindServiceHandlers/Terminal/TerminalRouter.rs`),
	/// Wind (`localPty`).
	pub const Local_PTY_Update_Icon: &str = "localPty:updateIcon";

	/// Wire method `localPty:updateProperty`.
	///
	/// Used by: Mountain (`WindServiceHandlers/Terminal/TerminalRouter.rs`),
	/// Wind (`localPty`).
	pub const Local_PTY_Update_Property: &str = "localPty:updateProperty";

	/// Wire method `localPty:updateTitle`.
	///
	/// Used by: Mountain (`WindServiceHandlers/Terminal/TerminalRouter.rs`),
	/// Wind (`localPty`).
	pub const Local_PTY_Update_Title: &str = "localPty:updateTitle";

	/// Wire method `localPty:write`.
	///
	/// Used by: Mountain (`WindServiceHandlers/Terminal/TerminalRouter.rs`),
	/// Wind (`localPty`).
	pub const Local_PTY_Write: &str = "localPty:write";

	// ---- log ----

	/// Wire method `log:createLogger`.
	///
	/// Used by: Mountain (`WindServiceHandlers/DispatchMatch.rs`), Wind
	/// (`log`).
	pub const Log_Create_Logger: &str = "log:createLogger";

	/// Wire method `log:registerLogger`.
	///
	/// Used by: Mountain (`WindServiceHandlers/DispatchMatch.rs`), Wind
	/// (`log`).
	pub const Log_Register_Logger: &str = "log:registerLogger";

	// ---- logger ----

	/// Wire method `logger:createLogger`.
	///
	/// Used by: Mountain (`WindServiceHandlers/DispatchMatch.rs`), Wind
	/// (`logger`).
	pub const Logger_Create_Logger: &str = "logger:createLogger";

	/// Wire method `logger:critical`.
	///
	/// Used by: Mountain (`WindServiceHandlers/DispatchMatch.rs`), Wind
	/// (`logger`).
	pub const Logger_Critical: &str = "logger:critical";

	/// Wire method `logger:debug`.
	///
	/// Used by: Mountain (`WindServiceHandlers/DispatchMatch.rs`), Wind
	/// (`logger`).
	pub const Logger_Debug: &str = "logger:debug";

	/// Wire method `logger:deregisterLogger`.
	///
	/// Used by: Mountain (`WindServiceHandlers/DispatchMatch.rs`), Wind
	/// (`logger`).
	pub const Logger_Deregister_Logger: &str = "logger:deregisterLogger";

	/// Wire method `logger:error`.
	///
	/// Used by: Mountain (`WindServiceHandlers/DispatchMatch.rs`), Wind
	/// (`logger`).
	pub const Logger_Error: &str = "logger:error";

	/// Wire method `logger:flush`.
	///
	/// Used by: Mountain (`WindServiceHandlers/DispatchMatch.rs`), Wind
	/// (`logger`).
	pub const Logger_Flush: &str = "logger:flush";

	/// Wire method `logger:getLevel`.
	///
	/// Used by: Mountain (`WindServiceHandlers/DispatchMatch.rs`), Wind
	/// (`logger`).
	pub const Logger_Get_Level: &str = "logger:getLevel";

	/// Wire method `logger:getRegisteredLoggers`.
	///
	/// Used by: Mountain (`WindServiceHandlers/DispatchMatch.rs`), Wind
	/// (`logger`).
	pub const Logger_Get_Registered_Loggers: &str =
		"logger:getRegisteredLoggers";

	/// Wire method `logger:info`.
	///
	/// Used by: Mountain (`WindServiceHandlers/DispatchMatch.rs`), Wind
	/// (`logger`).
	pub const Logger_Info: &str = "logger:info";

	/// Wire method `logger:log`.
	///
	/// Used by: Mountain (`WindServiceHandlers/DispatchMatch.rs`), Wind
	/// (`logger`).
	pub const Logger_Log: &str = "logger:log";

	/// Wire method `logger:registerLogger`.
	///
	/// Used by: Mountain (`WindServiceHandlers/DispatchMatch.rs`), Wind
	/// (`logger`).
	pub const Logger_Register_Logger: &str = "logger:registerLogger";

	/// Wire method `logger:setLevel`.
	///
	/// Used by: Mountain (`WindServiceHandlers/DispatchMatch.rs`), Wind
	/// (`logger`).
	pub const Logger_Set_Level: &str = "logger:setLevel";

	/// Wire method `logger:setVisibility`.
	///
	/// Used by: Mountain (`WindServiceHandlers/DispatchMatch.rs`), Wind
	/// (`logger`).
	pub const Logger_Set_Visibility: &str = "logger:setVisibility";

	/// Wire method `logger:trace`.
	///
	/// Used by: Mountain (`WindServiceHandlers/DispatchMatch.rs`), Wind
	/// (`logger`).
	pub const Logger_Trace: &str = "logger:trace";

	/// Wire method `logger:warn`.
	///
	/// Used by: Mountain (`WindServiceHandlers/DispatchMatch.rs`), Wind
	/// (`logger`).
	pub const Logger_Warn: &str = "logger:warn";

	// ---- menubar ----

	/// Wire method `menubar:updateMenubar`.
	///
	/// Used by: Mountain (`WindServiceHandlers/DispatchMatch.rs`), Wind
	/// (`menubar`).
	pub const Menubar_Update_Menubar: &str = "menubar:updateMenubar";

	// ---- model ----

	/// Wire method `model:close`.
	///
	/// Used by: Mountain (`WindServiceHandlers/Model/ModelRouter.rs`), Wind
	/// (`model`).
	pub const Model_Close: &str = "model:close";

	/// Wire method `model:get`.
	///
	/// Used by: Mountain (`WindServiceHandlers/Model/ModelRouter.rs`), Wind
	/// (`model`).
	pub const Model_Get: &str = "model:get";

	/// Wire method `model:getAll`.
	///
	/// Used by: Mountain (`WindServiceHandlers/Model/ModelRouter.rs`), Wind
	/// (`model`).
	pub const Model_Get_All: &str = "model:getAll";

	/// Wire method `model:open`.
	///
	/// Used by: Mountain (`WindServiceHandlers/Model/ModelRouter.rs`), Wind
	/// (`model`).
	pub const Model_Open: &str = "model:open";

	/// Wire method `model:revert`.
	///
	/// Used by: Mountain (`WindServiceHandlers/Model/ModelRouter.rs`), Wind
	/// (`model`).
	pub const Model_Revert: &str = "model:revert";

	/// Wire method `model:setEncoding`.
	///
	/// Used by: Mountain (`WindServiceHandlers/Model/ModelRouter.rs`), Wind
	/// (`model`).
	pub const Model_Set_Encoding: &str = "model:setEncoding";

	/// Wire method `model:setReadonly`.
	///
	/// Used by: Mountain (`WindServiceHandlers/Model/ModelRouter.rs`), Wind
	/// (`model`).
	pub const Model_Set_Readonly: &str = "model:setReadonly";

	/// Wire method `model:updateContent`.
	///
	/// Used by: Mountain (`WindServiceHandlers/Model/ModelRouter.rs`), Wind
	/// (`model`).
	pub const Model_Update_Content: &str = "model:updateContent";

	// ---- native ----

	/// Wire method `native:openExternal`.
	///
	/// Used by: Mountain (`WindServiceHandlers/DispatchMatch.rs`), Wind
	/// (`native`).
	pub const Native_Open_External: &str = "native:openExternal";

	/// Wire method `native:showItemInFolder`.
	///
	/// Used by: Mountain (`WindServiceHandlers/DispatchMatch.rs`), Wind
	/// (`native`).
	pub const Native_Show_Item_In_Folder: &str = "native:showItemInFolder";

	// ---- nativeHost ----

	/// Wire method `nativeHost:closeWindow`.
	///
	/// Used by: Mountain (`WindServiceHandlers/NativeHost/Router.rs`), Wind
	/// (`nativeHost`).
	pub const Native_Host_Close_Window: &str = "nativeHost:closeWindow";

	/// Wire method `nativeHost:exit`.
	///
	/// Used by: Mountain (`WindServiceHandlers/NativeHost/Router.rs`), Wind
	/// (`nativeHost`).
	pub const Native_Host_Exit: &str = "nativeHost:exit";

	/// Wire method `nativeHost:findFreePort`.
	///
	/// Used by: Mountain (`WindServiceHandlers/NativeHost/Router.rs`), Wind
	/// (`nativeHost`).
	pub const Native_Host_Find_Free_Port: &str = "nativeHost:findFreePort";

	/// Wire method `nativeHost:focusWindow`.
	///
	/// Used by: Mountain (`WindServiceHandlers/NativeHost/Router.rs`), Wind
	/// (`nativeHost`).
	pub const Native_Host_Focus_Window: &str = "nativeHost:focusWindow";

	/// Wire method `nativeHost:getActiveWindowId`.
	///
	/// Used by: Mountain (`WindServiceHandlers/NativeHost/Router.rs`), Wind
	/// (`nativeHost`).
	pub const Native_Host_Get_Active_Window_ID: &str =
		"nativeHost:getActiveWindowId";

	/// Wire method `nativeHost:getCurrentThermalState`.
	///
	/// Used by: Mountain (`WindServiceHandlers/NativeHost/Router.rs`), Wind
	/// (`nativeHost`).
	pub const Native_Host_Get_Current_Thermal_State: &str =
		"nativeHost:getCurrentThermalState";

	/// Wire method `nativeHost:getCursorScreenPoint`.
	///
	/// Used by: Mountain (`WindServiceHandlers/NativeHost/Router.rs`), Wind
	/// (`nativeHost`).
	pub const Native_Host_Get_Cursor_Screen_Point: &str =
		"nativeHost:getCursorScreenPoint";

	/// Wire method `nativeHost:getEnvironmentPaths`.
	///
	/// Used by: Mountain (`WindServiceHandlers/NativeHost/Router.rs`), Wind
	/// (`nativeHost`).
	pub const Native_Host_Get_Environment_Paths: &str =
		"nativeHost:getEnvironmentPaths";

	/// Wire method `nativeHost:getOSColorScheme`.
	///
	/// Used by: Mountain (`WindServiceHandlers/NativeHost/Router.rs`), Wind
	/// (`nativeHost`).
	pub const Native_Host_Get_OS_Color_Scheme: &str =
		"nativeHost:getOSColorScheme";

	/// Wire method `nativeHost:getOSProperties`.
	///
	/// Used by: Mountain (`WindServiceHandlers/NativeHost/Router.rs`), Wind
	/// (`nativeHost`).
	pub const Native_Host_Get_OS_Properties: &str =
		"nativeHost:getOSProperties";

	/// Wire method `nativeHost:getOSStatistics`.
	///
	/// Used by: Mountain (`WindServiceHandlers/NativeHost/Router.rs`), Wind
	/// (`nativeHost`).
	pub const Native_Host_Get_OS_Statistics: &str =
		"nativeHost:getOSStatistics";

	/// Wire method `nativeHost:getOSVirtualMachineHint`.
	///
	/// Used by: Mountain (`WindServiceHandlers/NativeHost/Router.rs`), Wind
	/// (`nativeHost`).
	pub const Native_Host_Get_OS_Virtual_Machine_Hint: &str =
		"nativeHost:getOSVirtualMachineHint";

	/// Wire method `nativeHost:getProcessId`.
	///
	/// Used by: Mountain (`WindServiceHandlers/NativeHost/Router.rs`), Wind
	/// (`nativeHost`).
	pub const Native_Host_Get_Process_ID: &str = "nativeHost:getProcessId";

	/// Wire method `nativeHost:getSystemIdleState`.
	///
	/// Used by: Mountain (`WindServiceHandlers/NativeHost/Router.rs`), Wind
	/// (`nativeHost`).
	pub const Native_Host_Get_System_Idle_State: &str =
		"nativeHost:getSystemIdleState";

	/// Wire method `nativeHost:getSystemIdleTime`.
	///
	/// Used by: Mountain (`WindServiceHandlers/NativeHost/Router.rs`), Wind
	/// (`nativeHost`).
	pub const Native_Host_Get_System_Idle_Time: &str =
		"nativeHost:getSystemIdleTime";

	/// Wire method `nativeHost:getWebSocketConfig`.
	///
	/// Used by: Mountain (`WindServiceHandlers/NativeHost/Router.rs`), Wind
	/// (`nativeHost`).
	pub const Native_Host_Get_Web_Socket_Config: &str =
		"nativeHost:getWebSocketConfig";

	/// Wire method `nativeHost:getWindowCount`.
	///
	/// Used by: Mountain (`WindServiceHandlers/NativeHost/Router.rs`), Wind
	/// (`nativeHost`).
	pub const Native_Host_Get_Window_Count: &str = "nativeHost:getWindowCount";

	/// Wire method `nativeHost:getWindows`.
	///
	/// Used by: Mountain (`WindServiceHandlers/NativeHost/Router.rs`), Wind
	/// (`nativeHost`).
	pub const Native_Host_Get_Windows: &str = "nativeHost:getWindows";

	/// Wire method `nativeHost:hasClipboard`.
	///
	/// Used by: Mountain (`WindServiceHandlers/NativeHost/Router.rs`), Wind
	/// (`nativeHost`).
	pub const Native_Host_Has_Clipboard: &str = "nativeHost:hasClipboard";

	/// Wire method `nativeHost:hasWSLFeatureInstalled`.
	///
	/// Used by: Mountain (`WindServiceHandlers/NativeHost/Router.rs`), Wind
	/// (`nativeHost`).
	pub const Native_Host_Has_WSL_Feature_Installed: &str =
		"nativeHost:hasWSLFeatureInstalled";

	/// Wire method `nativeHost:installShellCommand`.
	///
	/// Used by: Mountain (`WindServiceHandlers/NativeHost/Router.rs`), Wind
	/// (`nativeHost`).
	pub const Native_Host_Install_Shell_Command: &str =
		"nativeHost:installShellCommand";

	/// Wire method `nativeHost:isAdmin`.
	///
	/// Used by: Mountain (`WindServiceHandlers/NativeHost/Router.rs`), Wind
	/// (`nativeHost`).
	pub const Native_Host_Is_Admin: &str = "nativeHost:isAdmin";

	/// Wire method `nativeHost:isFullScreen`.
	///
	/// Used by: Mountain (`WindServiceHandlers/NativeHost/Router.rs`), Wind
	/// (`nativeHost`).
	pub const Native_Host_Is_Full_Screen: &str = "nativeHost:isFullScreen";

	/// Wire method `nativeHost:isMaximized`.
	///
	/// Used by: Mountain (`WindServiceHandlers/NativeHost/Router.rs`), Wind
	/// (`nativeHost`).
	pub const Native_Host_Is_Maximized: &str = "nativeHost:isMaximized";

	/// Wire method `nativeHost:isOnBatteryPower`.
	///
	/// Used by: Mountain (`WindServiceHandlers/NativeHost/Router.rs`), Wind
	/// (`nativeHost`).
	pub const Native_Host_Is_On_Battery_Power: &str =
		"nativeHost:isOnBatteryPower";

	/// Wire method `nativeHost:isPortFree`.
	///
	/// Used by: Mountain (`WindServiceHandlers/NativeHost/Router.rs`), Wind
	/// (`nativeHost`).
	pub const Native_Host_Is_Port_Free: &str = "nativeHost:isPortFree";

	/// Wire method `nativeHost:isPowerSaveBlockerStarted`.
	///
	/// Used by: Mountain (`WindServiceHandlers/NativeHost/Router.rs`), Wind
	/// (`nativeHost`).
	pub const Native_Host_Is_Power_Save_Blocker_Started: &str =
		"nativeHost:isPowerSaveBlockerStarted";

	/// Wire method `nativeHost:isRunningUnderARM64Translation`.
	///
	/// Used by: Mountain (`WindServiceHandlers/NativeHost/Router.rs`), Wind
	/// (`nativeHost`).
	pub const Native_Host_Is_Running_Under_ARM64_Translation: &str =
		"nativeHost:isRunningUnderARM64Translation";

	/// Wire method `nativeHost:isWindowAlwaysOnTop`.
	///
	/// Used by: Mountain (`WindServiceHandlers/NativeHost/Router.rs`), Wind
	/// (`nativeHost`).
	pub const Native_Host_Is_Window_Always_On_Top: &str =
		"nativeHost:isWindowAlwaysOnTop";

	/// Wire method `nativeHost:killProcess`.
	///
	/// Used by: Mountain (`WindServiceHandlers/NativeHost/Router.rs`), Wind
	/// (`nativeHost`).
	pub const Native_Host_Kill_Process: &str = "nativeHost:killProcess";

	/// Wire method `nativeHost:loadCertificates`.
	///
	/// Used by: Mountain (`WindServiceHandlers/NativeHost/Router.rs`), Wind
	/// (`nativeHost`).
	pub const Native_Host_Load_Certificates: &str =
		"nativeHost:loadCertificates";

	/// Wire method `nativeHost:lookupAuthorization`.
	///
	/// Used by: Mountain (`WindServiceHandlers/NativeHost/Router.rs`), Wind
	/// (`nativeHost`).
	pub const Native_Host_Lookup_Authorization: &str =
		"nativeHost:lookupAuthorization";

	/// Wire method `nativeHost:lookupKerberosAuthorization`.
	///
	/// Used by: Mountain (`WindServiceHandlers/NativeHost/Router.rs`), Wind
	/// (`nativeHost`).
	pub const Native_Host_Lookup_Kerberos_Authorization: &str =
		"nativeHost:lookupKerberosAuthorization";

	/// Wire method `nativeHost:maximizeWindow`.
	///
	/// Used by: Mountain (`WindServiceHandlers/NativeHost/Router.rs`), Wind
	/// (`nativeHost`).
	pub const Native_Host_Maximize_Window: &str = "nativeHost:maximizeWindow";

	/// Wire method `nativeHost:mergeAllWindowTabs`.
	///
	/// Used by: Mountain (`WindServiceHandlers/NativeHost/Router.rs`), Wind
	/// (`nativeHost`).
	pub const Native_Host_Merge_All_Window_Tabs: &str =
		"nativeHost:mergeAllWindowTabs";

	/// Wire method `nativeHost:minimizeWindow`.
	///
	/// Used by: Mountain (`WindServiceHandlers/NativeHost/Router.rs`), Wind
	/// (`nativeHost`).
	pub const Native_Host_Minimize_Window: &str = "nativeHost:minimizeWindow";

	/// Wire method `nativeHost:moveItemToTrash`.
	///
	/// Used by: Mountain (`WindServiceHandlers/NativeHost/Router.rs`), Wind
	/// (`nativeHost`).
	pub const Native_Host_Move_Item_To_Trash: &str =
		"nativeHost:moveItemToTrash";

	/// Wire method `nativeHost:moveWindowTabToNewWindow`.
	///
	/// Used by: Mountain (`WindServiceHandlers/NativeHost/Router.rs`), Wind
	/// (`nativeHost`).
	pub const Native_Host_Move_Window_Tab_To_New_Window: &str =
		"nativeHost:moveWindowTabToNewWindow";

	/// Wire method `nativeHost:moveWindowTop`.
	///
	/// Used by: Mountain (`WindServiceHandlers/NativeHost/Router.rs`), Wind
	/// (`nativeHost`).
	pub const Native_Host_Move_Window_Top: &str = "nativeHost:moveWindowTop";

	/// Wire method `nativeHost:newWindowTab`.
	///
	/// Used by: Mountain (`WindServiceHandlers/NativeHost/Router.rs`), Wind
	/// (`nativeHost`).
	pub const Native_Host_New_Window_Tab: &str = "nativeHost:newWindowTab";

	/// Wire method `nativeHost:notifyReady`.
	///
	/// Used by: Mountain (`WindServiceHandlers/NativeHost/Router.rs`), Wind
	/// (`nativeHost`).
	pub const Native_Host_Notify_Ready: &str = "nativeHost:notifyReady";

	/// Wire method `nativeHost:onDidChangeMaximizeState`.
	///
	/// Used by: Mountain (`WindServiceHandlers/NativeHost/Router.rs`), Wind
	/// (`nativeHost`).
	pub const Native_Host_On_Did_Change_Maximize_State: &str =
		"nativeHost:onDidChangeMaximizeState";

	/// Wire method `nativeHost:openAgentsWindow`.
	///
	/// Used by: Mountain (`WindServiceHandlers/NativeHost/Router.rs`), Wind
	/// (`nativeHost`).
	pub const Native_Host_Open_Agents_Window: &str =
		"nativeHost:openAgentsWindow";

	/// Wire method `nativeHost:openAuxiliaryWindow`.
	///
	/// Used by: Mountain (`WindServiceHandlers/NativeHost/Router.rs`), Wind
	/// (`nativeHost`).
	pub const Native_Host_Open_Auxiliary_Window: &str =
		"nativeHost:openAuxiliaryWindow";

	/// Wire method `nativeHost:openDevTools`.
	///
	/// Used by: Mountain (`WindServiceHandlers/NativeHost/Router.rs`), Wind
	/// (`nativeHost`).
	pub const Native_Host_Open_Dev_Tools: &str = "nativeHost:openDevTools";

	/// Wire method `nativeHost:openDevToolsWindow`.
	///
	/// Used by: Mountain (`WindServiceHandlers/NativeHost/Router.rs`), Wind
	/// (`nativeHost`).
	pub const Native_Host_Open_Dev_Tools_Window: &str =
		"nativeHost:openDevToolsWindow";

	/// Wire method `nativeHost:openExternal`.
	///
	/// Used by: Mountain (`WindServiceHandlers/NativeHost/Router.rs`), Wind
	/// (`nativeHost`).
	pub const Native_Host_Open_External: &str = "nativeHost:openExternal";

	/// Wire method `nativeHost:pickFileAndOpen`.
	///
	/// Used by: Mountain (`WindServiceHandlers/NativeHost/Router.rs`), Wind
	/// (`nativeHost`).
	pub const Native_Host_Pick_File_And_Open: &str =
		"nativeHost:pickFileAndOpen";

	/// Wire method `nativeHost:pickFileFolderAndOpen`.
	///
	/// Used by: Mountain (`WindServiceHandlers/NativeHost/Router.rs`), Wind
	/// (`nativeHost`).
	pub const Native_Host_Pick_File_Folder_And_Open: &str =
		"nativeHost:pickFileFolderAndOpen";

	/// Wire method `nativeHost:pickFolderAndOpen`.
	///
	/// Used by: Mountain (`WindServiceHandlers/NativeHost/Router.rs`), Wind
	/// (`nativeHost`).
	pub const Native_Host_Pick_Folder_And_Open: &str =
		"nativeHost:pickFolderAndOpen";

	/// Wire method `nativeHost:pickWorkspaceAndOpen`.
	///
	/// Used by: Mountain (`WindServiceHandlers/NativeHost/Router.rs`), Wind
	/// (`nativeHost`).
	pub const Native_Host_Pick_Workspace_And_Open: &str =
		"nativeHost:pickWorkspaceAndOpen";

	/// Wire method `nativeHost:positionWindow`.
	///
	/// Used by: Mountain (`WindServiceHandlers/NativeHost/Router.rs`), Wind
	/// (`nativeHost`).
	pub const Native_Host_Position_Window: &str = "nativeHost:positionWindow";

	/// Wire method `nativeHost:quit`.
	///
	/// Used by: Mountain (`WindServiceHandlers/NativeHost/Router.rs`), Wind
	/// (`nativeHost`).
	pub const Native_Host_Quit: &str = "nativeHost:quit";

	/// Wire method `nativeHost:readClipboardBuffer`.
	///
	/// Used by: Mountain (`WindServiceHandlers/NativeHost/Router.rs`), Wind
	/// (`nativeHost`).
	pub const Native_Host_Read_Clipboard_Buffer: &str =
		"nativeHost:readClipboardBuffer";

	/// Wire method `nativeHost:readClipboardFindText`.
	///
	/// Used by: Mountain (`WindServiceHandlers/NativeHost/Router.rs`), Wind
	/// (`nativeHost`).
	pub const Native_Host_Read_Clipboard_Find_Text: &str =
		"nativeHost:readClipboardFindText";

	/// Wire method `nativeHost:readClipboardText`.
	///
	/// Used by: Mountain (`WindServiceHandlers/NativeHost/Router.rs`), Wind
	/// (`nativeHost`).
	pub const Native_Host_Read_Clipboard_Text: &str =
		"nativeHost:readClipboardText";

	/// Wire method `nativeHost:readImage`.
	///
	/// Used by: Mountain (`WindServiceHandlers/NativeHost/Router.rs`), Wind
	/// (`nativeHost`).
	pub const Native_Host_Read_Image: &str = "nativeHost:readImage";

	/// Wire method `nativeHost:relaunch`.
	///
	/// Used by: Mountain (`WindServiceHandlers/NativeHost/Router.rs`), Wind
	/// (`nativeHost`).
	pub const Native_Host_Relaunch: &str = "nativeHost:relaunch";

	/// Wire method `nativeHost:reload`.
	///
	/// Used by: Mountain (`WindServiceHandlers/NativeHost/Router.rs`), Wind
	/// (`nativeHost`).
	pub const Native_Host_Reload: &str = "nativeHost:reload";

	/// Wire method `nativeHost:resolveProxy`.
	///
	/// Used by: Mountain (`WindServiceHandlers/NativeHost/Router.rs`), Wind
	/// (`nativeHost`).
	pub const Native_Host_Resolve_Proxy: &str = "nativeHost:resolveProxy";

	/// Wire method `nativeHost:saveWindowSplash`.
	///
	/// Used by: Mountain (`WindServiceHandlers/NativeHost/Router.rs`), Wind
	/// (`nativeHost`).
	pub const Native_Host_Save_Window_Splash: &str =
		"nativeHost:saveWindowSplash";

	/// Wire method `nativeHost:setBackgroundThrottling`.
	///
	/// Used by: Mountain (`WindServiceHandlers/NativeHost/Router.rs`), Wind
	/// (`nativeHost`).
	pub const Native_Host_Set_Background_Throttling: &str =
		"nativeHost:setBackgroundThrottling";

	/// Wire method `nativeHost:setDocumentEdited`.
	///
	/// Used by: Mountain (`WindServiceHandlers/NativeHost/Router.rs`), Wind
	/// (`nativeHost`).
	pub const Native_Host_Set_Document_Edited: &str =
		"nativeHost:setDocumentEdited";

	/// Wire method `nativeHost:setMinimumSize`.
	///
	/// Used by: Mountain (`WindServiceHandlers/NativeHost/Router.rs`), Wind
	/// (`nativeHost`).
	pub const Native_Host_Set_Minimum_Size: &str = "nativeHost:setMinimumSize";

	/// Wire method `nativeHost:setRepresentedFilename`.
	///
	/// Used by: Mountain (`WindServiceHandlers/NativeHost/Router.rs`), Wind
	/// (`nativeHost`).
	pub const Native_Host_Set_Represented_Filename: &str =
		"nativeHost:setRepresentedFilename";

	/// Wire method `nativeHost:setTitle`.
	///
	/// Used by: Mountain (`WindServiceHandlers/NativeHost/Router.rs`), Wind
	/// (`nativeHost`).
	pub const Native_Host_Set_Title: &str = "nativeHost:setTitle";

	/// Wire method `nativeHost:setWindowAlwaysOnTop`.
	///
	/// Used by: Mountain (`WindServiceHandlers/NativeHost/Router.rs`), Wind
	/// (`nativeHost`).
	pub const Native_Host_Set_Window_Always_On_Top: &str =
		"nativeHost:setWindowAlwaysOnTop";

	/// Wire method `nativeHost:showItemInFolder`.
	///
	/// Used by: Mountain (`WindServiceHandlers/NativeHost/Router.rs`), Wind
	/// (`nativeHost`).
	pub const Native_Host_Show_Item_In_Folder: &str =
		"nativeHost:showItemInFolder";

	/// Wire method `nativeHost:showMessageBox`.
	///
	/// Used by: Mountain (`WindServiceHandlers/NativeHost/Router.rs`), Wind
	/// (`nativeHost`).
	pub const Native_Host_Show_Message_Box: &str = "nativeHost:showMessageBox";

	/// Wire method `nativeHost:showNextWindowTab`.
	///
	/// Used by: Mountain (`WindServiceHandlers/NativeHost/Router.rs`), Wind
	/// (`nativeHost`).
	pub const Native_Host_Show_Next_Window_Tab: &str =
		"nativeHost:showNextWindowTab";

	/// Wire method `nativeHost:showOpenDialog`.
	///
	/// Used by: Mountain (`WindServiceHandlers/NativeHost/Router.rs`), Wind
	/// (`nativeHost`).
	pub const Native_Host_Show_Open_Dialog: &str = "nativeHost:showOpenDialog";

	/// Wire method `nativeHost:showPreviousWindowTab`.
	///
	/// Used by: Mountain (`WindServiceHandlers/NativeHost/Router.rs`), Wind
	/// (`nativeHost`).
	pub const Native_Host_Show_Previous_Window_Tab: &str =
		"nativeHost:showPreviousWindowTab";

	/// Wire method `nativeHost:showSaveDialog`.
	///
	/// Used by: Mountain (`WindServiceHandlers/NativeHost/Router.rs`), Wind
	/// (`nativeHost`).
	pub const Native_Host_Show_Save_Dialog: &str = "nativeHost:showSaveDialog";

	/// Wire method `nativeHost:startPowerSaveBlocker`.
	///
	/// Used by: Mountain (`WindServiceHandlers/NativeHost/Router.rs`), Wind
	/// (`nativeHost`).
	pub const Native_Host_Start_Power_Save_Blocker: &str =
		"nativeHost:startPowerSaveBlocker";

	/// Wire method `nativeHost:stopPowerSaveBlocker`.
	///
	/// Used by: Mountain (`WindServiceHandlers/NativeHost/Router.rs`), Wind
	/// (`nativeHost`).
	pub const Native_Host_Stop_Power_Save_Blocker: &str =
		"nativeHost:stopPowerSaveBlocker";

	/// Wire method `nativeHost:toggleDevTools`.
	///
	/// Used by: Mountain (`WindServiceHandlers/NativeHost/Router.rs`), Wind
	/// (`nativeHost`).
	pub const Native_Host_Toggle_Dev_Tools: &str = "nativeHost:toggleDevTools";

	/// Wire method `nativeHost:toggleFullScreen`.
	///
	/// Used by: Mountain (`WindServiceHandlers/NativeHost/Router.rs`), Wind
	/// (`nativeHost`).
	pub const Native_Host_Toggle_Full_Screen: &str =
		"nativeHost:toggleFullScreen";

	/// Wire method `nativeHost:toggleWindowAlwaysOnTop`.
	///
	/// Used by: Mountain (`WindServiceHandlers/NativeHost/Router.rs`), Wind
	/// (`nativeHost`).
	pub const Native_Host_Toggle_Window_Always_On_Top: &str =
		"nativeHost:toggleWindowAlwaysOnTop";

	/// Wire method `nativeHost:toggleWindowTabsBar`.
	///
	/// Used by: Mountain (`WindServiceHandlers/NativeHost/Router.rs`), Wind
	/// (`nativeHost`).
	pub const Native_Host_Toggle_Window_Tabs_Bar: &str =
		"nativeHost:toggleWindowTabsBar";

	/// Wire method `nativeHost:triggerPaste`.
	///
	/// Used by: Mountain (`WindServiceHandlers/NativeHost/Router.rs`), Wind
	/// (`nativeHost`).
	pub const Native_Host_Trigger_Paste: &str = "nativeHost:triggerPaste";

	/// Wire method `nativeHost:uninstallShellCommand`.
	///
	/// Used by: Mountain (`WindServiceHandlers/NativeHost/Router.rs`), Wind
	/// (`nativeHost`).
	pub const Native_Host_Uninstall_Shell_Command: &str =
		"nativeHost:uninstallShellCommand";

	/// Wire method `nativeHost:unmaximizeWindow`.
	///
	/// Used by: Mountain (`WindServiceHandlers/NativeHost/Router.rs`), Wind
	/// (`nativeHost`).
	pub const Native_Host_Unmaximize_Window: &str =
		"nativeHost:unmaximizeWindow";

	/// Wire method `nativeHost:updateTouchBar`.
	///
	/// Used by: Mountain (`WindServiceHandlers/NativeHost/Router.rs`), Wind
	/// (`nativeHost`).
	pub const Native_Host_Update_Touch_Bar: &str = "nativeHost:updateTouchBar";

	/// Wire method `nativeHost:updateWindowAccentColor`.
	///
	/// Used by: Mountain (`WindServiceHandlers/NativeHost/Router.rs`), Wind
	/// (`nativeHost`).
	pub const Native_Host_Update_Window_Accent_Color: &str =
		"nativeHost:updateWindowAccentColor";

	/// Wire method `nativeHost:updateWindowControls`.
	///
	/// Used by: Mountain (`WindServiceHandlers/NativeHost/Router.rs`), Wind
	/// (`nativeHost`).
	pub const Native_Host_Update_Window_Controls: &str =
		"nativeHost:updateWindowControls";

	/// Wire method `nativeHost:writeClipboardBuffer`.
	///
	/// Used by: Mountain (`WindServiceHandlers/NativeHost/Router.rs`), Wind
	/// (`nativeHost`).
	pub const Native_Host_Write_Clipboard_Buffer: &str =
		"nativeHost:writeClipboardBuffer";

	/// Wire method `nativeHost:writeClipboardFindText`.
	///
	/// Used by: Mountain (`WindServiceHandlers/NativeHost/Router.rs`), Wind
	/// (`nativeHost`).
	pub const Native_Host_Write_Clipboard_Find_Text: &str =
		"nativeHost:writeClipboardFindText";

	/// Wire method `nativeHost:writeClipboardText`.
	///
	/// Used by: Mountain (`WindServiceHandlers/NativeHost/Router.rs`), Wind
	/// (`nativeHost`).
	pub const Native_Host_Write_Clipboard_Text: &str =
		"nativeHost:writeClipboardText";

	// ---- nativeManagedSettings ----

	/// Wire method `nativeManagedSettings:getManagedSettings`.
	///
	/// Used by: Mountain
	/// (`WindServiceHandlers/ManagedSettings/NativeGetManaged.rs`), Wind
	/// (`nativeManagedSettings`).
	pub const Native_Managed_Settings_Get_Managed_Settings: &str =
		"nativeManagedSettings:getManagedSettings";

	/// Wire method `nativeManagedSettings:updatePolicyDefinitions`.
	///
	/// Used by: Mountain
	/// (`WindServiceHandlers/ManagedSettings/NativeUpdatePolicyDefinitions.
	/// rs`), Wind (`nativeManagedSettings`).
	pub const Native_Managed_Settings_Update_Policy_Definitions: &str =
		"nativeManagedSettings:updatePolicyDefinitions";

	// ---- notification ----

	/// Wire method `notification:endProgress`.
	///
	/// Used by: Mountain (`WindServiceHandlers/Notification.rs`), Wind
	/// (`notification`).
	pub const Notification_End_Progress: &str = "notification:endProgress";

	/// Wire method `notification:show`.
	///
	/// Used by: Mountain (`WindServiceHandlers/Notification.rs`), Wind
	/// (`notification`).
	pub const Notification_Show: &str = "notification:show";

	/// Wire method `notification:showProgress`.
	///
	/// Used by: Mountain (`WindServiceHandlers/Notification.rs`), Wind
	/// (`notification`).
	pub const Notification_Show_Progress: &str = "notification:showProgress";

	/// Wire method `notification:updateProgress`.
	///
	/// Used by: Mountain (`WindServiceHandlers/Notification.rs`), Wind
	/// (`notification`).
	pub const Notification_Update_Progress: &str =
		"notification:updateProgress";

	// ---- output ----

	/// Wire method `output:append`.
	///
	/// Used by: Mountain (`WindServiceHandlers/DispatchMatch.rs`), Wind
	/// (`output`).
	pub const Output_Append: &str = "output:append";

	// ---- process ----

	/// Wire method `process:getArch`.
	///
	/// Used by: Mountain (`WindServiceHandlers/DispatchMatch.rs`), Wind
	/// (`process`).
	pub const Process_Get_Arch: &str = "process:getArch";

	/// Wire method `process:getCpuInfo`.
	///
	/// Used by: Mountain (`WindServiceHandlers/DispatchMatch.rs`), Wind
	/// (`process`).
	pub const Process_Get_CPU_Info: &str = "process:getCpuInfo";

	/// Wire method `process:getExecPath`.
	///
	/// Used by: Mountain (`WindServiceHandlers/DispatchMatch.rs`), Wind
	/// (`process`).
	pub const Process_Get_Exec_Path: &str = "process:getExecPath";

	/// Wire method `process:getMemoryInfo`.
	///
	/// Used by: Mountain (`WindServiceHandlers/DispatchMatch.rs`), Wind
	/// (`process`).
	pub const Process_Get_Memory_Info: &str = "process:getMemoryInfo";

	/// Wire method `process:getPid`.
	///
	/// Used by: Mountain (`WindServiceHandlers/DispatchMatch.rs`), Wind
	/// (`process`).
	pub const Process_Get_PID: &str = "process:getPid";

	/// Wire method `process:getPlatform`.
	///
	/// Used by: Mountain (`WindServiceHandlers/DispatchMatch.rs`), Wind
	/// (`process`).
	pub const Process_Get_Platform: &str = "process:getPlatform";

	// ---- progress ----

	/// Wire method `progress:begin`.
	///
	/// Used by: Mountain (`WindServiceHandlers/DispatchMatch.rs`), Wind
	/// (`progress`).
	pub const Progress_Begin: &str = "progress:begin";

	/// Wire method `progress:end`.
	///
	/// Used by: Mountain (`WindServiceHandlers/DispatchMatch.rs`), Wind
	/// (`progress`).
	pub const Progress_End: &str = "progress:end";

	/// Wire method `progress:report`.
	///
	/// Used by: Mountain (`WindServiceHandlers/DispatchMatch.rs`), Wind
	/// (`progress`).
	pub const Progress_Report: &str = "progress:report";

	// ---- quickInput ----

	/// Wire method `quickInput:showInputBox`.
	///
	/// Used by: Mountain (`WindServiceHandlers/DispatchMatch.rs`), Wind
	/// (`quickInput`).
	pub const Quick_Input_Show_Input_Box: &str = "quickInput:showInputBox";

	/// Wire method `quickInput:showQuickPick`.
	///
	/// Used by: Mountain (`WindServiceHandlers/DispatchMatch.rs`), Wind
	/// (`quickInput`).
	pub const Quick_Input_Show_Quick_Pick: &str = "quickInput:showQuickPick";

	// ---- scm ----

	/// Wire method `scm:createSourceControl`.
	///
	/// Used by: Mountain (`WindServiceHandlers/DispatchMatch.rs`), Wind
	/// (`scm`).
	pub const SCM_Create_Source_Control: &str = "scm:createSourceControl";

	/// Wire method `scm:getSourceControls`.
	///
	/// Used by: Mountain (`WindServiceHandlers/DispatchMatch.rs`), Wind
	/// (`scm`).
	pub const SCM_Get_Source_Controls: &str = "scm:getSourceControls";

	/// Wire method `scm:setActiveProvider`.
	///
	/// Used by: Mountain (`WindServiceHandlers/DispatchMatch.rs`), Wind
	/// (`scm`).
	pub const SCM_Set_Active_Provider: &str = "scm:setActiveProvider";

	// ---- storage ----

	/// Wire method `storage:close`.
	///
	/// Used by: Mountain (`WindServiceHandlers/DispatchMatch.rs`), Wind
	/// (`storage`).
	pub const Storage_Close: &str = "storage:close";

	/// Wire method `storage:delete`.
	///
	/// Used by: Mountain (`WindServiceHandlers/DispatchMatch.rs`), Wind
	/// (`storage`).
	pub const Storage_Delete: &str = "storage:delete";

	/// Wire method `secrets:workbench`.
	///
	/// Used by: Mountain
	/// (`WindServiceHandlers/DispatchMatch/Invoke/MountainIPCInvoke.rs`,
	/// `WindServiceHandlers/Editor/Secrets`), Sky
	/// (`Bridge/Function/InstallSecretStorageProvider`), Wind (`IPC/Channel.
	/// Table.ts` mirror).
	pub const Secrets_Workbench: &str = "secrets:workbench";

	/// Wire method `storage:get`.
	///
	/// Used by: Mountain (`WindServiceHandlers/DispatchMatch.rs`), Wind
	/// (`storage`).
	pub const Storage_Get: &str = "storage:get";

	/// Wire method `storage:getItems`.
	///
	/// Used by: Mountain (`WindServiceHandlers/DispatchMatch.rs`), Wind
	/// (`storage`).
	pub const Storage_Get_Items: &str = "storage:getItems";

	/// Wire method `storage:isUsed`.
	///
	/// Used by: Mountain (`WindServiceHandlers/DispatchMatch.rs`), Wind
	/// (`storage`).
	pub const Storage_Is_Used: &str = "storage:isUsed";

	/// Wire method `storage:keys`.
	///
	/// Used by: Mountain (`WindServiceHandlers/DispatchMatch.rs`), Wind
	/// (`storage`).
	pub const Storage_Keys: &str = "storage:keys";

	/// Wire method `storage:logStorage`.
	///
	/// Used by: Mountain (`WindServiceHandlers/DispatchMatch.rs`), Wind
	/// (`storage`).
	pub const Storage_Log_Storage: &str = "storage:logStorage";

	/// Wire method `storage:onDidChangeItems`.
	///
	/// Used by: Mountain (`WindServiceHandlers/DispatchMatch.rs`), Wind
	/// (`storage`).
	pub const Storage_On_Did_Change_Items: &str = "storage:onDidChangeItems";

	/// Wire method `storage:optimize`.
	///
	/// Used by: Mountain (`WindServiceHandlers/DispatchMatch.rs`), Wind
	/// (`storage`).
	pub const Storage_Optimize: &str = "storage:optimize";

	/// Wire method `storage:set`.
	///
	/// Used by: Mountain (`WindServiceHandlers/DispatchMatch.rs`), Wind
	/// (`storage`).
	pub const Storage_Set: &str = "storage:set";

	/// Wire method `storage:updateItems`.
	///
	/// Used by: Mountain (`WindServiceHandlers/DispatchMatch.rs`), Wind
	/// (`storage`).
	pub const Storage_Update_Items: &str = "storage:updateItems";

	/// Wire method `storage:compareAndSwap`.
	///
	/// Used by: Mountain (`WindServiceHandlers/DispatchMatch.rs`), Wind
	/// (`storage`).
	pub const Storage_Compare_And_Swap: &str = "storage:compareAndSwap";

	// ---- tasks ----

	/// Wire method `tasks:executeTask`.
	///
	/// Used by: Mountain (`WindServiceHandlers/DispatchMatch.rs`), Wind
	/// (`tasks`).
	pub const Tasks_Execute_Task: &str = "tasks:executeTask";

	/// Wire method `tasks:getTaskExecution`.
	///
	/// Used by: Mountain (`WindServiceHandlers/DispatchMatch.rs`), Wind
	/// (`tasks`).
	pub const Tasks_Get_Task_Execution: &str = "tasks:getTaskExecution";

	/// Wire method `tasks:getTasks`.
	///
	/// Used by: Mountain (`WindServiceHandlers/DispatchMatch.rs`), Wind
	/// (`tasks`).
	pub const Tasks_Get_Tasks: &str = "tasks:getTasks";

	// ---- terminal ----

	/// Wire method `terminal:create`.
	///
	/// Used by: Mountain (`WindServiceHandlers/Terminal/TerminalRouter.rs`),
	/// Wind (`terminal`).
	pub const Terminal_Create: &str = "terminal:create";

	/// Wire method `terminal:dispose`.
	///
	/// Used by: Mountain (`WindServiceHandlers/Terminal/TerminalRouter.rs`),
	/// Wind (`terminal`).
	pub const Terminal_Dispose: &str = "terminal:dispose";

	/// Wire method `terminal:hide`.
	///
	/// Used by: Mountain (`WindServiceHandlers/Terminal/TerminalRouter.rs`),
	/// Wind (`terminal`).
	pub const Terminal_Hide: &str = "terminal:hide";

	/// Wire method `terminal:layoutInfo`.
	///
	/// Used by: Mountain (`WindServiceHandlers/Terminal/TerminalRouter.rs`),
	/// Wind (`terminal`).
	pub const Terminal_Layout_Info: &str = "terminal:layoutInfo";

	/// Wire method `terminal:sendText`.
	///
	/// Used by: Mountain (`WindServiceHandlers/Terminal/TerminalRouter.rs`),
	/// Wind (`terminal`).
	pub const Terminal_Send_Text: &str = "terminal:sendText";

	/// Wire method `terminal:show`.
	///
	/// Used by: Mountain (`WindServiceHandlers/Terminal/TerminalRouter.rs`),
	/// Wind (`terminal`).
	pub const Terminal_Show: &str = "terminal:show";

	// ---- text ----

	/// Wire method `text:open`.
	///
	/// Used by: Mountain (`WindServiceHandlers/Model/ModelRouter.rs`), Wind
	/// (`text`).
	pub const Text_Open: &str = "text:open";

	// ---- textFile ----

	/// Wire method `textFile:read`.
	///
	/// Used by: Mountain (`WindServiceHandlers/Model/ModelRouter.rs`), Wind
	/// (`textFile`).
	pub const Text_File_Read: &str = "textFile:read";

	/// Wire method `textFile:save`.
	///
	/// Used by: Mountain (`WindServiceHandlers/DispatchMatch.rs`), Wind
	/// (`textFile`).
	pub const Text_File_Save: &str = "textFile:save";

	/// Wire method `textFile:write`.
	///
	/// Used by: Mountain (`WindServiceHandlers/Model/ModelRouter.rs`), Wind
	/// (`textFile`).
	pub const Text_File_Write: &str = "textFile:write";

	// ---- themes ----

	/// Wire method `themes:getColorTheme`.
	///
	/// Used by: Mountain (`WindServiceHandlers/DispatchMatch.rs`), Wind
	/// (`themes`).
	pub const Themes_Get_Color_Theme: &str = "themes:getColorTheme";

	// ---- tree ----

	/// Wire method `tree:checkboxChanged`.
	///
	/// Used by: Mountain (`WindServiceHandlers/DispatchMatch.rs`), Wind
	/// (`tree`).
	pub const Tree_Checkbox_Changed: &str = "tree:checkboxChanged";

	/// Wire method `tree:collapseElement`.
	///
	/// Used by: Mountain (`WindServiceHandlers/DispatchMatch.rs`), Wind
	/// (`tree`).
	pub const Tree_Collapse_Element: &str = "tree:collapseElement";

	/// Wire method `tree:expandElement`.
	///
	/// Used by: Mountain (`WindServiceHandlers/DispatchMatch.rs`), Wind
	/// (`tree`).
	pub const Tree_Expand_Element: &str = "tree:expandElement";

	/// Wire method `tree:getChildren`.
	///
	/// Used by: Mountain (`WindServiceHandlers/DispatchMatch.rs`), Wind
	/// (`tree`).
	pub const Tree_Get_Children: &str = "tree:getChildren";

	/// Wire method `tree:hasResolve`.
	///
	/// Used by: Mountain (`WindServiceHandlers/DispatchMatch.rs`), Wind
	/// (`tree`).
	pub const Tree_Has_Resolve: &str = "tree:hasResolve";

	/// Wire method `tree:reveal`.
	///
	/// Used by: Mountain (`WindServiceHandlers/DispatchMatch.rs`), Wind
	/// (`tree`).
	pub const Tree_Reveal: &str = "tree:reveal";

	/// Wire method `tree:selectionChanged`.
	///
	/// Used by: Mountain (`WindServiceHandlers/DispatchMatch.rs`), Wind
	/// (`tree`).
	pub const Tree_Selection_Changed: &str = "tree:selectionChanged";

	/// Wire method `tree:visibilityChanged`.
	///
	/// Used by: Mountain (`WindServiceHandlers/DispatchMatch.rs`), Wind
	/// (`tree`).
	pub const Tree_Visibility_Changed: &str = "tree:visibilityChanged";

	// ---- update ----

	/// Wire method `update:applyUpdate`.
	///
	/// Used by: Mountain (`WindServiceHandlers/DispatchMatch.rs`), Wind
	/// (`update`).
	pub const Update_Apply_Update: &str = "update:applyUpdate";

	/// Wire method `update:checkForUpdates`.
	///
	/// Used by: Mountain (`WindServiceHandlers/DispatchMatch.rs`), Wind
	/// (`update`).
	pub const Update_Check_For_Updates: &str = "update:checkForUpdates";

	/// Wire method `update:downloadUpdate`.
	///
	/// Used by: Mountain (`WindServiceHandlers/DispatchMatch.rs`), Wind
	/// (`update`).
	pub const Update_Download_Update: &str = "update:downloadUpdate";

	/// Wire method `update:isLatestVersion`.
	///
	/// Used by: Mountain (`WindServiceHandlers/DispatchMatch.rs`), Wind
	/// (`update`).
	pub const Update_Is_Latest_Version: &str = "update:isLatestVersion";

	/// Wire method `update:quitAndInstall`.
	///
	/// Used by: Mountain (`WindServiceHandlers/DispatchMatch.rs`), Wind
	/// (`update`).
	pub const Update_Quit_And_Install: &str = "update:quitAndInstall";

	// ---- url ----

	/// Wire method `url:openExternal`.
	///
	/// Used by: Mountain (`WindServiceHandlers/NativeHost/OpenExternal.rs`),
	/// Wind (`url`).
	pub const URL_Open_External: &str = "url:openExternal";

	/// Wire method `url:registerExternalUriOpener`.
	///
	/// Used by: Mountain (`WindServiceHandlers/DispatchMatch.rs`), Wind
	/// (`url`).
	pub const URL_Register_External_URI_Opener: &str =
		"url:registerExternalUriOpener";

	// ---- window ----

	/// Wire method `window:getActiveWindowCount`.
	///
	/// Used by: Mountain (`WindServiceHandlers/DispatchMatch.rs`), Wind
	/// (`window`).
	pub const Window_Get_Active_Window_Count: &str =
		"window:getActiveWindowCount";

	/// Wire method `window:revealRange`.
	///
	/// Used by: Mountain (`WindServiceHandlers/DispatchMatch.rs`), Wind
	/// (`window`).
	pub const Window_Reveal_Range: &str = "window:revealRange";

	/// Wire method `window:setTitle`.
	///
	/// Used by: Mountain (`WindServiceHandlers/DispatchMatch.rs`), Wind
	/// (`window`).
	pub const Window_Set_Title: &str = "window:setTitle";

	// ---- workbench ----

	/// Wire method `workbench:getConfiguration`.
	///
	/// Used by: Mountain (`WindServiceHandlers/DispatchMatch.rs`), Wind
	/// (`workbench`).
	pub const Workbench_Get_Configuration: &str = "workbench:getConfiguration";

	// ---- workingCopy ----

	/// Wire method `workingCopy:getAllDirty`.
	///
	/// Used by: Mountain (`WindServiceHandlers/DispatchMatch.rs`), Wind
	/// (`workingCopy`).
	pub const Working_Copy_Get_All_Dirty: &str = "workingCopy:getAllDirty";

	/// Wire method `workingCopy:getDirtyCount`.
	///
	/// Used by: Mountain (`WindServiceHandlers/DispatchMatch.rs`), Wind
	/// (`workingCopy`).
	pub const Working_Copy_Get_Dirty_Count: &str = "workingCopy:getDirtyCount";

	/// Wire method `workingCopy:isDirty`.
	///
	/// Used by: Mountain (`WindServiceHandlers/DispatchMatch.rs`), Wind
	/// (`workingCopy`).
	pub const Working_Copy_Is_Dirty: &str = "workingCopy:isDirty";

	/// Wire method `workingCopy:setDirty`.
	///
	/// Used by: Mountain (`WindServiceHandlers/DispatchMatch.rs`), Wind
	/// (`workingCopy`).
	pub const Working_Copy_Set_Dirty: &str = "workingCopy:setDirty";

	// ---- workspace ----

	/// Wire method `workspace:openTextDocument`.
	///
	/// Used by: Mountain (`WindServiceHandlers/DispatchMatch.rs`), Wind
	/// (`workspace`).
	pub const Workspace_Open_Text_Document: &str = "workspace:openTextDocument";

	// ---- workspaces ----

	/// Wire method `workspaces:addFolder`.
	///
	/// Used by: Mountain
	/// (`WindServiceHandlers/Workspaces/WorkSpacesRouter.rs`), Wind
	/// (`workspaces`).
	pub const Workspaces_Add_Folder: &str = "workspaces:addFolder";

	/// Wire method `workspaces:addRecentlyOpened`.
	///
	/// Used by: Mountain
	/// (`WindServiceHandlers/Workspaces/WorkSpacesRouter.rs`), Wind
	/// (`workspaces`).
	pub const Workspaces_Add_Recently_Opened: &str =
		"workspaces:addRecentlyOpened";

	/// Wire method `workspaces:addWorkSpaceFolders`.
	///
	/// Used by: Mountain
	/// (`WindServiceHandlers/Workspaces/WorkSpacesRouter.rs`), Wind
	/// (`workspaces`).
	pub const Workspaces_Add_Work_Space_Folders: &str =
		"workspaces:addWorkSpaceFolders";

	/// Wire method `workspaces:clearRecentlyOpened`.
	///
	/// Used by: Mountain
	/// (`WindServiceHandlers/Workspaces/WorkSpacesRouter.rs`), Wind
	/// (`workspaces`).
	pub const Workspaces_Clear_Recently_Opened: &str =
		"workspaces:clearRecentlyOpened";

	/// Wire method `workspaces:createUntitledWorkspace`.
	///
	/// Used by: Mountain
	/// (`WindServiceHandlers/Workspaces/WorkSpacesRouter.rs`), Wind
	/// (`workspaces`).
	pub const Workspaces_Create_Untitled_Workspace: &str =
		"workspaces:createUntitledWorkspace";

	/// Wire method `workspaces:deleteUntitledWorkspace`.
	///
	/// Used by: Mountain
	/// (`WindServiceHandlers/Workspaces/WorkSpacesRouter.rs`), Wind
	/// (`workspaces`).
	pub const Workspaces_Delete_Untitled_Workspace: &str =
		"workspaces:deleteUntitledWorkspace";

	// ---- github ----

	/// Wire method `github:acquireAnonymousClient`.
	///
	/// Used by: Mountain
	/// (`WindServiceHandlers/GitHub/AcquireAnonymousClient.rs`),
	/// Wind (`github`).
	pub const GitHub_Acquire_Anonymous_Client: &str =
		"github:acquireAnonymousClient";

	/// Wire method `github:acquireClient`.
	///
	/// Used by: Mountain (`WindServiceHandlers/GitHub/AcquireClient.rs`), Wind
	/// (`github`).
	pub const GitHub_Acquire_Client: &str = "github:acquireClient";

	/// Wire method `github:releaseClient`.
	///
	/// Used by: Mountain (`WindServiceHandlers/GitHub/ReleaseClient.rs`), Wind
	/// (`github`).
	pub const GitHub_Release_Client: &str = "github:releaseClient";

	/// Wire method `github:request`.
	///
	/// Used by: Mountain (`WindServiceHandlers/GitHub/Request.rs`), Wind
	/// (`github`).
	pub const GitHub_Request: &str = "github:request";

	/// Wire method `github:cancelRequest`.
	///
	/// Used by: Mountain (`WindServiceHandlers/GitHub/CancelRequest.rs`), Wind
	/// (`github`).
	pub const GitHub_Cancel_Request: &str = "github:cancelRequest";

	/// Wire method `githubCredentials:resolveClient`.
	///
	/// Used by: Mountain
	/// (`WindServiceHandlers/GitHub/CredentialsResolveClient.rs`), Wind
	/// (`githubCredentials`).
	pub const GitHub_Credentials_Resolve_Client: &str =
		"githubCredentials:resolveClient";

	/// Wire method `githubCredentials:getToken`.
	///
	/// Used by: Mountain (`WindServiceHandlers/GitHub/CredentialsGetToken.rs`),
	/// Wind (`githubCredentials`).
	pub const GitHub_Credentials_Get_Token: &str = "githubCredentials:getToken";

	// ---- localTranscription ----

	/// Wire method `localTranscription:getModelStatus`.
	///
	/// Used by: Mountain
	/// (`WindServiceHandlers/LocalTranscription/GetModelStatus.rs`), Wind
	/// (`localTranscription`).
	pub const Local_Transcription_Get_Model_Status: &str =
		"localTranscription:getModelStatus";

	/// Wire method `localTranscription:importModel`.
	///
	/// Used by: Mountain
	/// (`WindServiceHandlers/LocalTranscription/ImportModel.rs`),
	/// Wind (`localTranscription`).
	pub const Local_Transcription_Import_Model: &str =
		"localTranscription:importModel";

	/// Wire method `localTranscription:start`.
	///
	/// Used by: Mountain (`WindServiceHandlers/LocalTranscription/Start.rs`),
	/// Wind (`localTranscription`).
	pub const Local_Transcription_Start: &str = "localTranscription:start";

	/// Wire method `localTranscription:pushAudio`.
	///
	/// Used by: Mountain
	/// (`WindServiceHandlers/LocalTranscription/PushAudio.rs`),
	/// Wind (`localTranscription`).
	pub const Local_Transcription_Push_Audio: &str =
		"localTranscription:pushAudio";

	/// Wire method `localTranscription:stop`.
	///
	/// Used by: Mountain (`WindServiceHandlers/LocalTranscription/Stop.rs`),
	/// Wind (`localTranscription`).
	pub const Local_Transcription_Stop: &str = "localTranscription:stop";

	/// Wire method `localTranscription:cancel`.
	///
	/// Used by: Mountain (`WindServiceHandlers/LocalTranscription/Cancel.rs`),
	/// Wind (`localTranscription`).
	pub const Local_Transcription_Cancel: &str = "localTranscription:cancel";

	// ---- languageModelEndpoint ----

	/// Wire method `languageModelEndpoint:describe`.
	///
	/// Used by: Mountain
	/// (`WindServiceHandlers/LanguageModelEndpoint/Describe.rs`), Wind
	/// (`languageModelEndpoint`).
	pub const Language_Model_Endpoint_Describe: &str =
		"languageModelEndpoint:describe";

	/// Wire method `languageModelEndpoint:complete`.
	///
	/// Used by: Mountain
	/// (`WindServiceHandlers/LanguageModelEndpoint/Complete.rs`), Wind
	/// (`languageModelEndpoint`).
	pub const Language_Model_Endpoint_Complete: &str =
		"languageModelEndpoint:complete";
}

/// The status words the surface inventory rows carry.
///
/// Used by: Store (`Mechanism`, `Surface` validation and census), Maintain
/// (inventory projections).
pub mod Status {
	/// A collector derives the surface from the tree.
	///
	/// Used by: Store (`Mechanism`, `Surface`), Maintain.
	pub const Derived: &str = "Derived";

	/// No collector reads this mechanism yet.
	///
	/// Used by: Store (`Mechanism`), Maintain.
	pub const Pending: &str = "Pending";

	/// The mechanism is deliberately excluded from the inventory.
	///
	/// Used by: Store (`Mechanism`), Maintain.
	pub const Excluded: &str = "Excluded";

	/// A surface declared by a contract rather than read from the tree.
	///
	/// Used by: Store (`Surface` validation and census), Maintain.
	pub const Declared: &str = "Declared";

	/// A surface observed at run time.
	///
	/// Used by: Store (`Surface` validation and census), Maintain.
	pub const Observed: &str = "Observed";

	/// A surface a collector expects but does not find.
	///
	/// Used by: Store (`Surface` validation and census), Maintain.
	pub const Hole: &str = "Hole";
}

/// The collector names the mechanism rows point at.
///
/// Used by: Store (`Mechanism` rows), Rest (the `Fact` collectors name the
/// mechanism they feed).
pub mod Collector {
	/// No collector reads this mechanism yet.
	///
	/// Used by: Store (`Mechanism`).
	pub const Pending: &str = "Pending";

	/// The channel-registration collector (`Fact::Declaration::Channels`).
	///
	/// Used by: Store (`Mechanism`), Rest.
	pub const Channels: &str = "Channels";

	/// The proxy-identifier collector (`Fact::Declaration::Proxies`).
	///
	/// Used by: Store (`Mechanism`), Rest.
	pub const Proxies: &str = "Proxies";

	/// The command-registration collector (`Fact::Declaration::Commands`).
	///
	/// Used by: Store (`Mechanism`), Rest.
	pub const Commands: &str = "Commands";

	/// The keybinding-rule collector (`Fact::Scan::Collect`).
	///
	/// Used by: Store (`Mechanism`), Rest.
	pub const Keybindings: &str = "Keybindings";

	/// The menu-item collector (`Fact::Member::Menus`).
	///
	/// Used by: Store (`Mechanism`), Rest.
	pub const Menus: &str = "Menus";

	/// The extension-point collector (`Fact::Scan::Collect`).
	///
	/// Used by: Store (`Mechanism`), Rest.
	pub const Extension_Points: &str = "ExtensionPoints";

	/// The service-decorator collector (`Fact::Declaration::Services`).
	///
	/// Used by: Store (`Mechanism`), Rest.
	pub const Services: &str = "Services";
}

/// The provider words a surface row carries.
///
/// Used by: Store (`Surface` validation), Maintain (inventory projections).
pub mod Provider {
	/// Implemented in this tree.
	///
	/// Used by: Store (`Surface`).
	pub const Native: &str = "Native";

	/// Provided by the upstream dependency unchanged.
	///
	/// Used by: Store (`Surface`).
	pub const Upstream: &str = "Upstream";

	/// Replaced by an emulation layer.
	///
	/// Used by: Store (`Surface`).
	pub const Emulated: &str = "Emulated";

	/// Reached over a remote boundary.
	///
	/// Used by: Store (`Surface`).
	pub const Remote: &str = "Remote";

	/// Accepted and discarded.
	///
	/// Used by: Store (`Surface`).
	pub const Discard: &str = "Discard";

	/// No provider named.
	///
	/// Used by: Store (`Surface`).
	pub const Unknown: &str = "Unknown";
}
