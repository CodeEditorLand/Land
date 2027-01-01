# Workflow Example #1: Application Startup and Handshake

**Goal:**

- Launch the entire [`Land`][Land] 🏞️ application.
- Cover the [`Mountain`][Mountain] ⛰️ native backend.
- Cover the [`Sky`][Sky] 🌌 and [`Wind`][Wind] 🍃 UI.
- Cover the [`Cocoon`][Cocoon] 🦋 extension host.
- Detail the critical startup sequence.
- Detail the extension-host handshake and the [`Vine`][Vine] 🌿 gRPC connection.
- Detail the initialization of all core services.
- Set the stage for all other user interactions.

This is the foundational workflow that enables all others.

---

## Table of Contents 📑

1. [Workflow Map](#workflow-map)
2. [Phase 1: Native Application Startup](#phase-1-native-application-startup)
3. [Phase 2: Cocoon and the Extension-Host Handshake](#phase-2-cocoon-and-the-extension-host-handshake)
4. [Phase 3: Launching the Workbench](#phase-3-launching-the-workbench)
5. [Handshake Guarantees](#handshake-guarantees)
6. [Related Documentation](#related-documentation)

---

## Workflow Map 🗺️

```mermaid
sequenceDiagram
    participant User as User
    participant Mountain as Mountain<br/>(Native Backend)
    participant Vine as Vine gRPC<br/>(127.0.0.1:50051 / :50052)
    participant Cocoon as Cocoon<br/>(Node.js Extension Host)
    participant ExtHost as Vanilla ExtHost<br/>(in Cocoon)
    participant Sky as Sky + Wind<br/>(Renderer)
    participant Rest as Rest<br/>(Compiled Workbench)

    User->>Mountain: Launch Land
    activate Mountain
    Mountain->>Mountain: Boot::Fn (single-instance claim, env, Tokio, CLI, state)
    Mountain->>Mountain: Setup::Fn (registrations, main window, env/runtime)
    deactivate Mountain

    activate Mountain
    par Post-setup stage 1
        Mountain->>Mountain: Configuration merge
    and
        Mountain->>Mountain: Extension scan
    end
    Mountain->>Vine: Start gRPC server (127.0.0.1:50051)
    Mountain->>Cocoon: Spawn Node.js (Main.js) with LAND_INIT_DATA_FILE, LAND_EXTHOST_SOCKET, ports, token
    deactivate Mountain

    activate Cocoon
    Cocoon->>Cocoon: BuildInitData / VerifyCommit / VerifyPackaging
    Cocoon->>Cocoon: Listen on LAND_EXTHOST_SOCKET
    Cocoon->>Vine: Start Cocoon gRPC server (127.0.0.1:50052)
    Cocoon->>Cocoon: Import extensionHostProcess.js in-process
    ExtHost->>Cocoon: Connect to pipe and send Ready
    Cocoon->>ExtHost: Send InitData
    ExtHost->>Cocoon: Send Initialized
    Cocoon->>Cocoon: Create RPCProtocol / MainContext / ExtHostContext
    Cocoon->>Cocoon: Register MainContext Relay bridge and Reverse dispatcher
    Cocoon->>ExtHost: Drive workspace, configuration, and extensions
    deactivate Cocoon

    activate Mountain
    Mountain->>Vine: ConnectToSideCar("cocoon-main", http://127.0.0.1:50052) with retry/backoff
    Vine-->>Mountain: Connected
    Mountain->>Cocoon: $acceptLanguageIds, $acceptDefaultProfile
    deactivate Mountain

    activate Sky
    Sky->>Sky: RouteShell.Active selects a shell
    Sky->>Sky: Wind preload installs window.vscode
    Sky->>Rest: Load /Static/Application/vs/code/browser/workbench/workbench.js
    Sky->>Sky: InstallSkyBridge (sky:// channels)
    Sky->>Mountain: MountainIPCInvoke lifecycle:advancePhase (3, then 4)
    deactivate Sky

    Note over Mountain,Rest: System Ready for User Interaction
```

---

## Phase 1: Native Application Startup 🚀

[`Mountain`][Mountain] ⛰️ owns this phase.

1. **Application Launch**
   ([`Element/Mountain/Configuration/Source/Binary/Main/Entry.rs`][Mountain2]).
    - **Action:** The user launches the [`Land`][Land] 🏞️ application.
    - `Boot::Fn` claims or forwards the single-instance lock before any
      environment, keyring, logging, or runtime setup.
    - It prepares the environment, keyring, and dev log, installs the panic
      hook, and builds the Tokio runtime.
    - It parses CLI queries and routes, seeds the application state and
      workspace, and creates the [`Echo`][Echo] 📣 scheduler.
    - It resolves the localhost port and log level, then builds the Tauri
      application with plugins, URI schemes, and the invoke handler.
    - It runs `Setup::Fn`, then enters the Tauri event loop with startup timing
      and graceful shutdown.

2. **Setup Hook**
   ([`Element/Mountain/Configuration/Source/Binary/Main/AppLifecycle/Setup.rs`][Mountain3]).
    - **Action:** The Tauri setup hook runs.
    - It runs the lifecycle prelude, registers the deep-link protocol, and
      registers tray, commands, and the IPC server.
    - It builds the main window and installs the close-requested intercept and
      destroyed-window extension-lock cleanup.
    - It starts the readiness-gated single-instance deep-link delivery flusher.
    - It resolves userdata directories, then creates the `MountainEnvironment`
      and `ApplicationRunTime` in [`Services.rs`][Mountain4]. The environment
      implements the [`Common`][Common] 🧑🏻‍🏭 traits; the runtime is the engine for
      running effects and wraps the environment.
    - It registers the status reporter and advanced features, and registers
      [`Wind`][Wind] 🍃 advanced sync when the selected route uses shims.
    - It spawns the detached post-setup sequence.

3. **Post-Setup Sequence**
   ([`Element/Mountain/Configuration/Source/Binary/Main/AppLifecycle/PostSetup.rs`][Mountain5]).
    - **Action:** The background task runs the long-running startup stages
      without blocking the setup hook.
    - It waits for the userdata directory task and trusts the local workspace.
    - **Stage 1:** the single configuration merge runs in parallel with the
      extension scan. `ConfigurationInitialize` loads `settings.json` files and
      seeds defaults from the generated `Land.ConfigurationModel/1` model; the
      scan populates `ScannedExtensions` and never feeds the merge, so no
      post-scan re-merge is needed.
    - **Stage 2:** the [`Vine`][Vine] 🌿 gRPC server starts. It needs neither
      configuration nor the extension scan.
    - [`Vine/Server/Initialize.rs`][Mountain6] validates both addresses and
      serves `MountainVinegRPCService`, `CocoonServiceImpl`, and
      `RendererService` on `127.0.0.1:50051` with HTTP/1.1 accepted, gRPC-Web
      support, a 4 MB message limit, the session-token interceptor, and
      connection limits. The [`Cocoon`][Cocoon] 🦋 address (`127.0.0.1:50052`) is
      validated as the remote endpoint only.
    - **Stage 3:** the [`Cocoon`][Cocoon] 🦋 and [`Air`][Air] 🪁 sidecars start
      in parallel. [`Cocoon`][Cocoon] 🦋 is skipped when the route does not
      spawn it or when `Disable=true`.
    - The lifecycle advances to `Ready`, and `Restored` / `Eventually` fallbacks
      are scheduled at 8 s and 15 s.

4. **Spawning [`Cocoon`][Cocoon] 🦋**
   ([`ProcessManagement/CocoonManagement/Lifecycle/InitializeCocoon.rs`][Mountain7],
   [`Launch/LaunchAndManageCocoonSideCar.rs`][Mountain8]).
    - **Action:** `CocoonStart::Fn` calls `InitializeCocoon`, which skips when
      `Spawn=0|false` or when the `ExtensionHostCocoon` feature is off, and
      otherwise launches the sidecar. A launch failure is logged and the
      workbench continues in degraded mode.
    - `LaunchAndManageCocoonSideCar` resolves the compiled entry
      `Element/Cocoon/Target/Bootstrap/Implementation/Cocoon/Main.js` through
      [`ResolveBootstrapScript.rs`][Mountain9].
    - It clears the extension file-system provider registry and the reserved
      subscription registry so a fresh extension host starts with no stale
      scheme entries or listener handles.
    - It sweeps stale [`Cocoon`][Cocoon] 🦋 processes, resolves Node through
      `NodeResolver`, and builds the child environment in
      [`BuildCocoonEnvironment.rs`][Mountain10].
    - It constructs the extension-host initialization payload through
      [`InitializationData.rs`][Mountain11]: workspace folders, extensions,
      environment, and `landConfiguration` carrying configuration data and keys.
      It writes `CocoonInitData.json` in the application data directory and
      passes the path as `LAND_INIT_DATA_FILE`.
    - It spawns the Node.js process, forwards its IO, stores the PID, and wires
      the restart handler and health monitor.
    - A detached task calls
      `Vine::Client::Connection::ConnectToSideCar("cocoon-main", "http://127.0.0.1:50052")`
      and lets the [`Vine`][Vine] 🌿 client own the retry/backoff loop until
      [`Cocoon`][Cocoon] 🦋 binds. Once connected, it pushes `$acceptLanguageIds`
      so `vscode.languages.getLanguages()` is populated, and
      `$acceptDefaultProfile` so the extension host has the real default shell;
      both idempotent pushes repeat across the handshake window.

---

## Phase 2: [`Cocoon`][Cocoon] 🦋 and the Extension-Host Handshake 🤝

[`Cocoon`][Cocoon] 🦋 owns this phase.

5. **[`Cocoon`][Cocoon] 🦋 Bootstrap**
   ([`Element/Cocoon/Source/Bootstrap/Implementation/Cocoon/Main.ts`][Cocoon2]).
    - **Action:** The [`Cocoon`][Cocoon] 🦋 process runs its composition root.
    - `ResolveOut` resolves the [`Rest`][Rest] ⛱️ output tree that holds
      `vs/workbench/api/node/extensionHostProcess.js`.
    - `HostingPlan` selects the hosting mode. `CocoonInProcess` is the default
      and runs this composition root; `CocoonChild` (selected by
      `LAND_EXTHOST_CHILD=1`), `WebWorker`, `ServerChild`, and `None` are the
      other rows.
    - `BuildInitData` reads `LAND_INIT_DATA_FILE` when it is set and readable,
      normalizes the payload, and otherwise synthesizes InitData from the
      [`Rest`][Rest] ⛱️ product and extension roots.
    - `VerifyCommit` checks the InitData commit against the product commit;
      `VerifyPackaging` requires an ESM package with an `out/` entry when the
      [`Rest`][Rest] ⛱️ package declares one.
    - The debug health server starts and exposes the extension-host lifecycle
      and `MainContext` ledger.
    - `TransportPlan` selects the transport. `Pipe` and `Bridge` listen on
      `LAND_EXTHOST_SOCKET`; `InheritedSocket`, `MessagePort`, and `Stdio` are
      the other rows. [`Mountain`][Mountain] ⛰️ pins
      `LAND_EXTHOST_TRANSPORT=Pipe`.
    - [`Cocoon`][Cocoon] 🦋 listens on the named pipe or socket, starts its
      [`Vine`][Vine] 🌿 gRPC server on `127.0.0.1:${COCOON_GRPC_PORT || 50052}`,
      and installs the connection handler.

6. **Extension-Host Handshake**
   ([`Bootstrap/Implementation/Cocoon/Port/Function/RunPort.ts`][Cocoon3],
   [`Protocol/Handshake/Function/CreateHandshake.ts`][Cocoon4]).
    - **Action:** The extension host connects back to the pipe, and the
      Ready/InitData/Initialized handshake runs.
    - The vanilla extension host sends `Ready` (`MessageType.Ready`).
    - [`Cocoon`][Cocoon] 🦋 sends the InitData payload as JSON bytes.
    - The extension host sends `Initialized` (`MessageType.Initialized`).
    - [`Cocoon`][Cocoon] 🦋 creates `RPCProtocol` from
      `vs/workbench/services/extensions/common/rpcProtocol.js`, loads
      `MainContext` and `ExtHostContext` from
      `vs/workbench/api/common/extHost.protocol.js`, and calls `StartHost`.
    - `StartHost` resets the process-wide relay capture, resets the
      extension-host lifecycle cell, registers the `MainContext` bridge, creates
      the `Protocol/Reverse` dispatcher, and runs `Drive` to seed the workspace,
      configuration, and extensions.
    - The stalled-handshake budget is 30 s
      ([`DefaultHandshakeTimeoutMs.ts`][Cocoon5]). A timeout logs
      `Cocoon:Handshake:Timeout:<ms>` and closes the port; transport failures
      log `Cocoon:Handshake:...` and close explicitly.
    - Extensions activate by event through the vanilla extension host's
      `ExtHostExtensionService`. [`Mountain`][Mountain] ⛰️ can request exact-id
      activation with `$activate` and event activation with `$activateByEvent`;
      [`Cocoon`][Cocoon] 🦋's `Protocol/Reverse` dispatches both to the ext
      host.

7. **Hosting the Vanilla Extension Host** ([`Main.ts`][Cocoon2]).
    - **Action:** On the default `CocoonInProcess` path, [`Cocoon`][Cocoon] 🦋
      sets `LAND_VSCODE_OUT`, `VSCODE_EXTHOST_IPC_HOOK`, `VSCODE_PARENT_PID`,
      and `_VSCODE_FILE_ROOT`, installs the exit gate, and imports
      `vs/workbench/api/node/extensionHostProcess.js` in-process.
    - Default single-process hosting: the same process that owns the IPC
      listener imports the extension host; there is no child spawn and no
      parent/child relay on the default `CocoonInProcess` path.
    - The `CocoonChild` (`LAND_EXTHOST_CHILD=1`), `WebWorker`, and `Stdio`
      hosting variants remain available. `CocoonChild` imports the vanilla
      extension host in a separate child process; `WebWorker` runs it in a
      `worker_threads` Worker over a `MessagePort`; `Stdio` uses the
      stdio-framed child.
    - The exit gate replaces `process.exit` before the import so the vanilla
      terminate path first waits up to 1500 ms for in-flight storage RPCs
      (`$setValue`, `$initializeExtensionStorage`,
      `$registerExtensionStorageKeysToSync`) to flush.
    - At this point extensions can activate and register providers for Workflow
      #3 (Language Features) and Workflow #6 (Webviews).

8. **MainContext Relay and Reverse Bridge**
   ([`Protocol/MainContext.ts`][Cocoon6], [`Protocol/Relay.ts`][Cocoon7],
   [`Protocol/Reverse.ts`][Cocoon8]).
    - **Action:** The generated `MainThreadProtocol` table
      ([`Source/Protocol/Generated/MainThreadProtocol.ts`][Cocoon9]) classifies
      every method with explicit ownership rows. Its header records ownership
      counts `StockRenderer=565`, `Mountain=0`, `Split=0` (`AwaitRenderer=262`,
      `ReplyRoutingRequired=262`, `AuthoredOwnershipExceptions=0`). Six authored
      `Native` bootstrap replies override the table in
      [`MainContext/Value/NativeHandlers.ts`][Cocoon10]: `$getCommands`,
      `$getTools`, `$getExtension`, `$asBrowserUri`, `$logExtensionHostMessage`,
      and `$getInitialState`.
    - `Relay` methods forward through `Protocol/Relay`'s `CreateRelay` hook to
      [`Mountain`][Mountain] ⛰️'s `Vine.CocoonService/ProcessMountainRequest`
      over loopback gRPC with the per-session `x-vine-auth-token` metadata. The
      route policy comes from `Configuration/Route`: loopback addresses, a
      required token, and optional TLS (`MOUNTAIN_ENABLE_TLS`,
      `MOUNTAIN_TLS_CA`).
    - A [`Mountain`][Mountain] ⛰️ `-32601`, `Unimplemented`, or
      `Method ... not found` rejection records
      `Cocoon:MainContext:Relay:Passthrough:<surface>/$<method>:<detail>` and
      resolves `undefined`. Other failures record
      `Cocoon:MainContext:Relay:Failed:<surface>/$<method>:<detail>` and
      propagate.
    - Reverse calls from [`Mountain`][Mountain] ⛰️ and [`Sky`][Sky] 🌌 arrive
      over [`Vine`][Vine] 🌿 gRPC and dispatch through `Protocol/Reverse.ts` to
      the `ExtHostContext` proxies (`webview.*`, `progress.cancel`, `tree.*`,
      `scm.*`, `quickInput.*`, `decorations.provide`, `uri.handle`, `test.*`,
      configuration, workspace, model/document, file-operation, terminal, task,
      debug, authentication, status-bar, command, tree-interaction, and
      language-feature families). Unmapped methods answer
      `Cocoon:Reverse:UnmappedRequest:<method>` or
      `Cocoon:Reverse:UnmappedNotification:<method>`.
    - On the [`Mountain`][Mountain] ⛰️ side,
      [`Vine/Server/MountainVinegRPCService.rs`][Mountain12] dispatches
      `process_cocoon_request` through [`Track.rs`][Mountain13]. The `Track`
      dispatcher has 29 domains, 659 `EffectClaims` rows, and 388 `MainThread`
      claims; all 565 `MainThread` methods are covered (39 explicit
      `GenericRequest` routes plus 526 `Track`-claimed methods).

---

## Phase 3: Launching the Workbench 🖥️

[`Sky`][Sky] 🌌, [`Wind`][Wind] 🍃, and [`Rest`][Rest] ⛱️ own this phase.

9. **[`Sky`][Sky] 🌌 Page and Route Shell**
   ([`Element/Sky/Source/pages/index.astro`][Sky2],
   [`Shell/RouteShell.ts`][Sky3]).
    - **Action:** The renderer requests the workbench page.
    - `RouteShell.Active` selects the shell from the `Variant`, `LandRoute`, or
      route-preset environment, with `Browser` as the default.
    - The shell row derives the workbench layout, embedder, and bundled pack
      from [`Wind`][Wind] 🍃's route manifest.
    - The page emits one shared `CSP.ts` content security policy and, in
      manifest mode, loads the prebuilt [`Rest`][Rest] ⛱️ bundle through
      `Workbench/Manifest.astro`.

10. **[`Wind`][Wind] 🍃 Preload** ([`Element/Wind/Source/Preload.ts`][Wind2],
    [`Function/Install/Function/Install.ts`][Wind3]).
    - **Action:** The workbench layout installs the [`Wind`][Wind] 🍃 preload
      before the workbench module loads.
    - It sets `window.vscode` with the `ipcRenderer` shim (Tauri `invoke` and
      events), `process`, `context`, `webFrame`, `webUtils`, and
      `ipcMessagePort.acquire`.
    - `ipcMessagePort.acquire` serves the extension-host message port handshake
      and marks `globalThis.__LAND_EXTHOST_SHIM__ = true` so workbench patches
      know the renderer shim does not answer extension-host RPC.
    - It records `window.__WIND_PRELOAD_READY__ = true`.

11. **Loading the [`Rest`][Rest] ⛱️ Workbench**
    ([`Element/Sky/Source/Workbench/Mountain.astro`][Sky4],
    [`Workbench/Boot.ts`][Sky5]).
    - **Action:** `Mountain.astro` imports the [`Wind`][Wind] 🍃 preload, calls
      `InstallHost`, and loads the [`Rest`][Rest] ⛱️ workbench bundle from
      `/Static/Application/vs/code/browser/workbench/workbench.js`.
    - `InstallSkyBridge` registers the `sky://` channels and their handlers; the
      generated [`SkyChannels.ts`][Sky6] lists 182 channels.
    - The layout calls `AdvanceWorkbenchLifecycle`, which invokes
      `MountainIPCInvoke` `lifecycle:advancePhase` with phase 3 and then phase 4
      after 1500 ms, and marks `land:mountain:phase:restored` /
      `land:mountain:phase:eventually`.
    - The File Explorer, editor services, command palette, and Monaco run in the
      [`Rest`][Rest] ⛱️ workbench. They reach [`Mountain`][Mountain] ⛰️ through
      Tauri IPC (`MountainIPCInvoke`), `sky://` events, and [`Rest`][Rest] ⛱️'s
      `IPCRenderer` polyfill, and reach extensions through
      [`Mountain`][Mountain] ⛰️'s relay to [`Cocoon`][Cocoon] 🦋.
    - The application is now fully initialized and ready for user interaction.

---

## Handshake Guarantees 🛡️

| Concern                  | Current behavior                                                                                                                                                     |
| ------------------------ | -------------------------------------------------------------------------------------------------------------------------------------------------------------------- |
| Extension-host handshake | `Ready` → InitData JSON → `Initialized`, then `RPCProtocol` starts; 30 s stalled-handshake timeout.                                                                  |
| MainContext calls        | 565 generated methods, all `Relay`; six `Native` bootstrap replies; [`Mountain`][Mountain] ⛰️ `-32601`/`Unimplemented` degrades through `Passthrough`.                 |
| Reverse calls            | [`Vine`][Vine] 🌿 gRPC requests and notifications dispatch through `Protocol/Reverse.ts`; unmapped methods answer `Unmapped*`.                                         |
| [`Vine`][Vine] 🌿 gRPC     | Loopback only, per-session `x-vine-auth-token`, optional TLS; [`Mountain`][Mountain] ⛰️ binds `127.0.0.1:50051`, [`Cocoon`][Cocoon] 🦋 binds `127.0.0.1:50052`.      |
| InitData                 | [`Mountain`][Mountain] ⛰️ writes `CocoonInitData.json` and sets `LAND_INIT_DATA_FILE`; [`Cocoon`][Cocoon] 🦋 reads and normalizes it, or synthesizes it when absent. |
| Startup degradation      | A failed [`Cocoon`][Cocoon] 🦋 launch is logged and the workbench continues without extensions; [`Air`][Air] 🪁 failures are non-fatal.                                |

---

## Related Documentation 📖

- [Workflow][Workflow] - workflow index and per-Element architecture table
- [Opening a File from the UI][WorkflowOpeningAFileFromTheUI] - Workflow #2
- [Invoking a Language Feature (Hover
  Provider)][WorkflowInvokingALanguageFeatureHoverProvider] - Workflow #3
- [Saving a File with Save
  Participants][WorkflowSavingAFileWithSaveParticipants] - Workflow #4
- [Executing a Command from the Command
  Palette][WorkflowExecutingACommandFromTheCommandPalette] - Workflow #5
- [Creating and Interacting with a Webview
  Panel][WorkflowCreatingAndInteractingWithAWebviewPanel] - Workflow #6
- [Creating and Interacting with an Integrated
  Terminal][WorkflowCreatingAndInteractingWithAnIntegratedTerminal] - Workflow
  #7
- [User Data Synchronization][WorkflowUserDataSynchronization] - Workflow #9
- [Running Extension Tests][WorkflowRunningExtensionTests] - Workflow #10
- [Tier-Gated Implementation
  Selection][WorkflowTierGatedImplementationSelection] - Workflow #11
- [InterComponentProtocol][InterComponentProtocol] - Tauri IPC, gRPC, and
  connection lifecycle

---

**Project Maintainers:** Source Open
([Source/Open@Editor.Land](mailto:Source/Open@Editor.Land)) |
[GitHub Repository](https://github.com/CodeEditorLand/Land) |
[Report an Issue](https://github.com/CodeEditorLand/Land/issues)

---

## Reference Links 🔗

[Air]:
	https://github.com/CodeEditorLand/Air/blob/Current/Documentation/GitHub/README.md
[Cache]:
	https://github.com/CodeEditorLand/Cache/blob/Current/Documentation/GitHub/README.md
[Cocoon]:
	https://github.com/CodeEditorLand/Cocoon/blob/Current/Documentation/GitHub/README.md
[Common]:
	https://github.com/CodeEditorLand/Common/blob/Current/Documentation/GitHub/README.md
[Echo]:
	https://github.com/CodeEditorLand/Echo/blob/Current/Documentation/GitHub/README.md
[Editor]: https://github.com/DependencyCodeEditorLand/Editor
[Exchange]:
	https://github.com/CodeEditorLand/Exchange/blob/Current/Documentation/GitHub/README.md
[Grove]:
	https://github.com/CodeEditorLand/Grove/blob/Current/Documentation/GitHub/README.md
[Land]: https://github.com/CodeEditorLand/Land
[Maintain]:
	https://github.com/CodeEditorLand/Maintain/blob/Current/Documentation/GitHub/README.md
[Mist]:
	https://github.com/CodeEditorLand/Mist/blob/Current/Documentation/GitHub/README.md
[Mountain]:
	https://github.com/CodeEditorLand/Mountain/blob/Current/Documentation/GitHub/README.md
[Rest]:
	https://github.com/CodeEditorLand/Rest/blob/Current/Documentation/GitHub/README.md
[SideCar]:
	https://github.com/CodeEditorLand/SideCar/blob/Current/Documentation/GitHub/README.md
[Sky]:
	https://github.com/CodeEditorLand/Sky/blob/Current/Documentation/GitHub/README.md
[Vine]:
	https://github.com/CodeEditorLand/Vine/blob/Current/Documentation/GitHub/README.md
[Wind]:
	https://github.com/CodeEditorLand/Wind/blob/Current/Documentation/GitHub/README.md
[Worker]:
	https://github.com/CodeEditorLand/Worker/blob/Current/Documentation/GitHub/README.md
[Mountain2]:
	https://github.com/CodeEditorLand/Mountain/blob/Current/Configuration/Source/Binary/Main/Entry.rs
[Mountain3]:
	https://github.com/CodeEditorLand/Mountain/blob/Current/Configuration/Source/Binary/Main/AppLifecycle/Setup.rs
[Mountain4]:
	https://github.com/CodeEditorLand/Mountain/blob/Current/Configuration/Source/Binary/Main/AppLifecycle/Services.rs
[Mountain5]:
	https://github.com/CodeEditorLand/Mountain/blob/Current/Configuration/Source/Binary/Main/AppLifecycle/PostSetup.rs
[Mountain6]:
	https://github.com/CodeEditorLand/Mountain/blob/Current/Configuration/Source/Vine/Server/Initialize.rs
[Mountain7]:
	https://github.com/CodeEditorLand/Mountain/blob/Current/Configuration/Source/ProcessManagement/CocoonManagement/Lifecycle/InitializeCocoon.rs
[Mountain8]:
	https://github.com/CodeEditorLand/Mountain/blob/Current/Configuration/Source/ProcessManagement/CocoonManagement/Launch/LaunchAndManageCocoonSideCar.rs
[Mountain9]:
	https://github.com/CodeEditorLand/Mountain/blob/Current/Configuration/Source/ProcessManagement/CocoonManagement/Launch/ResolveBootstrapScript.rs
[Mountain10]:
	https://github.com/CodeEditorLand/Mountain/blob/Current/Configuration/Source/ProcessManagement/CocoonManagement/Launch/BuildCocoonEnvironment.rs
[Mountain11]:
	https://github.com/CodeEditorLand/Mountain/blob/Current/Configuration/Source/ProcessManagement/InitializationData.rs
[Cocoon2]:
	https://github.com/CodeEditorLand/Cocoon/blob/Current/Source/Bootstrap/Implementation/Cocoon/Main.ts
[Cocoon3]:
	https://github.com/CodeEditorLand/Cocoon/blob/Current/Source/Bootstrap/Implementation/Cocoon/Port/Function/RunPort.ts
[Cocoon4]:
	https://github.com/CodeEditorLand/Cocoon/blob/Current/Source/Protocol/Handshake/Function/CreateHandshake.ts
[Cocoon5]:
	https://github.com/CodeEditorLand/Cocoon/blob/Current/Source/Protocol/Handshake/Value/DefaultHandshakeTimeoutMs.ts
[Cocoon6]:
	https://github.com/CodeEditorLand/Cocoon/blob/Current/Source/Protocol/MainContext.ts
[Cocoon7]:
	https://github.com/CodeEditorLand/Cocoon/blob/Current/Source/Protocol/Relay.ts
[Cocoon8]:
	https://github.com/CodeEditorLand/Cocoon/blob/Current/Source/Protocol/Reverse.ts
[Cocoon9]:
	https://github.com/CodeEditorLand/Cocoon/blob/Current/Source/Protocol/Generated/MainThreadProtocol.ts
[Cocoon10]:
	https://github.com/CodeEditorLand/Cocoon/blob/Current/Source/Protocol/MainContext/Value/NativeHandlers.ts
[Mountain12]:
	https://github.com/CodeEditorLand/Mountain/blob/Current/Configuration/Source/Vine/Server/MountainVinegRPCService.rs
[Mountain13]:
	https://github.com/CodeEditorLand/Mountain/blob/Current/Configuration/Source/Track.rs
[Sky2]:
	https://github.com/CodeEditorLand/Sky/blob/Current/Source/pages/index.astro
[Sky3]:
	https://github.com/CodeEditorLand/Sky/blob/Current/Source/Shell/RouteShell.ts
[Wind2]: https://github.com/CodeEditorLand/Wind/blob/Current/Source/Preload.ts
[Wind3]:
	https://github.com/CodeEditorLand/Wind/blob/Current/Source/Function/Install/Function/Install.ts
[Sky4]:
	https://github.com/CodeEditorLand/Sky/blob/Current/Source/Workbench/Mountain.astro
[Sky5]:
	https://github.com/CodeEditorLand/Sky/blob/Current/Source/Workbench/Boot.ts
[Sky6]:
	https://github.com/CodeEditorLand/Sky/blob/Current/Source/Function/Generated/SkyChannels.ts
[Workflow]:
	https://github.com/CodeEditorLand/Land/blob/Current/Documentation/GitHub/Workflow.md
[WorkflowOpeningAFileFromTheUI]:
	https://github.com/CodeEditorLand/Land/blob/Current/Documentation/GitHub/Workflow/OpeningAFileFromTheUI.md
[WorkflowInvokingALanguageFeatureHoverProvider]:
	https://github.com/CodeEditorLand/Land/blob/Current/Documentation/GitHub/Workflow/InvokingALanguageFeatureHoverProvider.md
[WorkflowSavingAFileWithSaveParticipants]:
	https://github.com/CodeEditorLand/Land/blob/Current/Documentation/GitHub/Workflow/SavingAFileWithSaveParticipants.md
[WorkflowExecutingACommandFromTheCommandPalette]:
	https://github.com/CodeEditorLand/Land/blob/Current/Documentation/GitHub/Workflow/ExecutingACommandFromTheCommandPalette.md
[WorkflowCreatingAndInteractingWithAWebviewPanel]:
	https://github.com/CodeEditorLand/Land/blob/Current/Documentation/GitHub/Workflow/CreatingAndInteractingWithAWebviewPanel.md
[WorkflowCreatingAndInteractingWithAnIntegratedTerminal]:
	https://github.com/CodeEditorLand/Land/blob/Current/Documentation/GitHub/Workflow/CreatingAndInteractingWithAnIntegratedTerminal.md
[WorkflowUserDataSynchronization]:
	https://github.com/CodeEditorLand/Land/blob/Current/Documentation/GitHub/Workflow/UserDataSynchronization.md
[WorkflowRunningExtensionTests]:
	https://github.com/CodeEditorLand/Land/blob/Current/Documentation/GitHub/Workflow/RunningExtensionTests.md
[WorkflowTierGatedImplementationSelection]:
	https://github.com/CodeEditorLand/Land/blob/Current/Documentation/GitHub/Workflow/TierGatedImplementationSelection.md
[InterComponentProtocol]:
	https://github.com/CodeEditorLand/Land/blob/Current/Documentation/GitHub/InterComponentProtocol.md
