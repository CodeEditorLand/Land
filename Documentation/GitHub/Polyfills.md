# Polyfills and Compatibility Shims

This document catalogues every polyfill, shim, and compatibility layer that
enables the `VS Code` workbench and extension host to function inside
[`Land`][Land] 🏞️'s `Tauri` WebView and `Node.js` sidecar architecture. These
layers translate `Electron` and `Node.js` APIs into their `Tauri` and `Rust`
equivalents without modifying upstream `VS Code` source code.

[`Land`][Land] 🏞️ is built from 17 Elements: [`Air`][Air] 🪁,
[`Cache`][Cache] 📦, [`Cocoon`][Cocoon] 🦋, [`Common`][Common] 🧑🏻‍🏭,
[`Echo`][Echo] 📣, [`Exchange`][Exchange] 🔁, [`Grove`][Grove] 🌳,
[`Maintain`][Maintain] 💪🏻, [`Mist`][Mist] 🌫️, [`Mountain`][Mountain] ⛰️,
[`Rest`][Rest] ⛱️, [`SideCar`][SideCar] 🚃, [`Sky`][Sky] 🌌, [`Vine`][Vine] 🌿,
[`Water`][Water] 💧, [`Wind`][Wind] 🍃, and [`Worker`][Worker] 🍩.
[`Rest`][Rest] ⛱️ owns the compiled `VS Code` tree and its shell polyfills;
[`Wind`][Wind] 🍃 owns the preload and shim layer; [`Sky`][Sky] 🌌 owns the
workbench shells, the shared `CSP.ts`, and `SkyBridge`; [`Cocoon`][Cocoon] 🦋
hosts the vanilla extension host in-process; [`Grove`][Grove] 🌳 is the
`Rust`/`WASM` extension host; [`Mountain`][Mountain] ⛰️ is the `Tauri` backend;
[`Water`][Water] 💧 is a retired research archive excluded from the root Cargo
workspace; [`Maintain`][Maintain] 💪🏻 owns generation (`Codegen Protocol`,
`Codegen Surface`, `Codegen LanguageFeatureSurface`, `Codegen Reverse` and
`Codegen MainThreadProtocol`) and provides the `Rust` CLI verbs. Telemetry is
`OTLP`-only and a development opt-in; [`Vine`][Vine] 🌿 gRPC is loopback with a
token and optional `TLS`; `Maintain Build` selects a `--Profile <name>` (for
example `debug`, `debug-electron`, `production`, `release`, `web-browser`,
`bundler-preparation`, `oxc-bundle`, `swc-bundle`, and route profiles such as
`debug-electron-bundled`) and a shell `--Variant <name>`.

---

## Table of Contents 📑

1. [Wind Preload Shim](#wind-preload-shim)
2. [SkyBridge](#skybridge)
3. [Cocoon Initialization Prelude](#cocoon-initialization-prelude)
4. [Rest Transform Pipeline](#rest-transform-pipeline)
5. [Worker Service Worker](#worker-service-worker)
6. [LandFix Diagnostics](#landfix-diagnostics)
7. [Telemetry Bridge](#telemetry-bridge)
8. [Polyfill Lifecycle](#polyfill-lifecycle)
9. [Global Namespace](#global-namespace)
10. [Related Documentation](#related-documentation)

---

## [`Wind`][Wind] 🍃 Preload Shim 🛡️

The preload shim establishes the `VS Code` workbench execution environment
inside the `Tauri` WebView. The Electron workbench layout loads it through
`Element/Sky/Source/Workbench/Electron/Wind/Preload.ts`, a wrapper that imports
`Install()` from `@codeeditorland/wind`
(`Element/Wind/Source/Function/Install/Function/Install.ts`) and awaits the
returned `Ready` promise before the workbench bundle evaluates.
`Element/Wind/Source/Preload.ts` is the standalone `Tauri` script entry that
installs the same `window.vscode` shape and dispatches `land-preload-ready`.

### Execution Order 🚀

```mermaid
sequenceDiagram
    participant WebView as Tauri WebView
    participant Wrapper as Electron/Wind/Preload.ts
    participant Install as Wind Install.ts
    participant Workbench as Workbench Bundle

    WebView->>Wrapper: import ./Wind/Preload.js
    Wrapper->>Install: Install()
    Install->>Install: ResolveConfiguration() via MountainGetWorkbenchConfiguration
    Install->>Install: assign window.preloadGlobals and window.vscode
    Install->>Install: set window.__WIND_PRELOAD_READY__ = true
    Wrapper-->>WebView: Ready resolves (land:preload mark/measure)
    WebView->>Workbench: Load Rest workbench bundle
    Workbench->>Workbench: Read window.vscode.* for IPC and process info
```

### Shimming Strategy ⚙️

The `Preload` shim defines the following global replacements:

| VS Code Expectation         | Land Implementation                                                                                                       | Mechanism                                                                                                                                                                                                                  |
| --------------------------- | ------------------------------------------------------------------------------------------------------------------------- | -------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- |
| `window.vscode.ipcRenderer` | Tauri `invoke()` wrapper or the live renderer shim                                                                        | Getter/setter forwarding to `window.__IPC_RENDERER__` in `Element/Wind/Source/Function/Install/Function/Install.ts`; the live renderer is installed by `Element/Rest/Configuration/Source/Rewrite/Polyfill/IPCRenderer.ts` |
| `process.env`               | `Configuration.userEnv` from `MountainGetWorkbenchConfiguration`                                                          | `CreateProcess` in `Element/Wind/Source/Function/Install/Function/CreateProcess.ts`                                                                                                                                        |
| `process.platform` / `arch` | Host values from `MountainGetWorkbenchConfiguration`, `"web"` fallback                                                    | `CreateProcess`                                                                                                                                                                                                            |
| `process.versions`          | Host values from `MountainGetWorkbenchConfiguration`; `node: "20.0.0"`, `electron: "0.0.0"`, `chrome` from the user agent | `CreateProcess`                                                                                                                                                                                                            |
| `process.cwd()`             | `VSCODE_CWD`, falling back to `appRoot`                                                                                   | `ResolveConfiguration` and `CreateProcess`                                                                                                                                                                                 |
| `process.argv`              | Empty array                                                                                                               | `CreateProcess`                                                                                                                                                                                                            |
| `process.nextTick()`        | Browser microtask/timer implementation                                                                                    | `CreateProcess`                                                                                                                                                                                                            |
| `webFrame` (`Electron`)     | Zoom cache with `window:setZoom` / `window:getZoom`                                                                       | `Install.ts`; writes the `--zoom-level` CSS custom property and forwards to [`Mountain`][Mountain] ⛰️                                                                                                                      |
| `webUtils.getPathForFile`   | Host path from `tauri://drag-drop`, else `file://<name>`                                                                  | `PathForFile` in `Element/Wind/Source/Function/Install/Function/PathForFile.ts`                                                                                                                                            |
| `ipcMessagePort.acquire`    | Extension-host `MessageChannel` handshake                                                                                 | `Install.ts`; posts the port under the nonce and answers Ready/Initialized                                                                                                                                                 |

`Element/Wind/Source/Preload.ts` additionally installs `window.vscode` with
`context`, `ipcMessagePort`, `ipcRenderer`, `process`, `webFrame`, and
`webUtils` on a `Tauri` host and dispatches `land-preload-ready`.

### Diagnostic Tag 🔬

`Element/Wind/Source/Preload.ts` emits a `preload-shim` diagnostic entry through
`RenderDevLog`:

```text
[Preload] window.vscode installed keys=...
[Preload] skipped non-Tauri host
```

This diagnostic is visible in [`Mountain`][Mountain] ⛰️'s `dev-log` when
`Trace=preload-shim` is set. It confirms the shim is active in the real
`WebView` (not an `Astro` `SSR` pass where `window` is a `Node.js` polyfill).

---

## SkyBridge 🌐

`SkyBridge` (`Element/Sky/Source/Function/Sky/Bridge.ts`) is the runtime event
routing bridge between `Tauri`'s `IPC` system and the `VS Code` workbench's
internal message channel system. It is composed of focused sub-modules in the
`Bridge/` directory:

- `InstallCommands.ts` - `sky://command/*` handlers (execute, register,
  unregister)
- `InstallBootMarks.ts` - answers `sky://diagnostic/get-boot-marks` with the
  webview's `performance.mark` entries
- `InstallComments.ts` - comment-state mirror and viewlet bridge
  (`sky://comments/threads-changed`, `ICommentService`)
- `InstallDebug.ts` - debug breakpoint gutter sync
  (`sky://debug/addBreakpoints`)
- `InstallDeadChannelListeners.ts` - [`Sky`][Sky] 🌌 listeners for
  [`Mountain`][Mountain] ⛰️ channels that have no dedicated installer
  (configuration reload, extension refresh, security notices, status bar,
  terminal pids, tree-view UI state, workspace trust, window maximize)
- `InstallDiagnostics.ts` - language diagnostics relay to `Monaco`
- `InstallEditorAndOutput.ts` - `sky://workspace/applyEdit`, `save`, `saveAll`,
  `saveAs`, and output-channel channels (`create`, `append`, `clear`, `replace`,
  `show`, `hide`, `dispose`)
- `InstallEditorOperations.ts` - `Monaco` content debounce (300 ms) ->
  `sky:model:contentChanged` -> `$acceptModelChanged` -> [`Cocoon`][Cocoon] 🦋
  `onDidChangeTextDocument`
- `InstallFanOut.ts` - fan-out dispatcher for multi-subscriber channels
- `InstallInlineCompletions.ts` -
  `ILanguageFeaturesService.inlineCompletionsProvider.register()` relay
- `InstallLanguageFeatures.ts` - wildcard Monaco language-feature providers
  forwarding `language:provide*` / `language:prepare*` channels (including the
  formatting, color-presentation, multi-document-highlight, drop-edit,
  prepare-paste and paste-edit channels)
- `InstallNotebooks.ts` - notebook lifecycle mirror, kernel registration and
  execution bridge
- `InstallProgressTerminalWorkSpace.ts` - progress notifications and terminal
  events
- `InstallSearch.ts` - workspace search result forwarding
- `InstallSimpleRelays.ts` - single-line `DOM` `CustomEvent` relays (language
  config, theme, etc.)
- `InstallStatusbar.ts` - `sky://statusbar/*` status-bar entry lifecycle
- `InstallTasksAndDecorations.ts` - task and file-decoration event relay,
  including the `sky://decorations/changed` provider refresh
- `InstallTests.ts` - test controller/run/profile/diff bridge into
  `ITestService` / `ITestProfileService` / `ITestResultService` (coverage stays
  a DOM relay)
- `InstallTreeView.ts` - tree-view selection, expand/collapse, reveal
  (`sky://tree-view/*`)
- `InstallUIRequests.ts` - `sky://ui/show-message-request`, quick-pick,
  input-box
- `InstallWebView.ts` - webview panel/view/custom-editor channels, message
  forwarding and disposal, and the serializer channels
  (`sky://webview/registerSerializer` / `unregisterSerializer`)

It translates events between two systems:

### Event Translation 📊

| `sky://` Channel                             | VS Code Workbench Effect                       | Direction                                |
| -------------------------------------------- | ---------------------------------------------- | ---------------------------------------- |
| `sky://configuration/changed`                | `IConfigurationService.reloadConfiguration`    | [`Mountain`][Mountain] ⛰️ -> `Workbench` |
| `sky://extensions/installed` / `uninstalled` | `workbench.extensions.action.refreshExtension` | [`Mountain`][Mountain] ⛰️ -> `Workbench` |
| `sky://security/incident`                    | `INotificationService.error` / `warn` / `info` | [`Mountain`][Mountain] ⛰️ -> `Workbench` |
| `sky://statusbar/create`                     | status-bar entry update (`SetOrUpdateEntry`)   | [`Mountain`][Mountain] ⛰️ -> `Workbench` |
| `sky://decorations/changed`                  | `IDecorationsService` provider refresh         | [`Mountain`][Mountain] ⛰️ -> `Workbench` |
| `sky://comments/threads-changed`             | `ICommentService` comment-thread mirror        | [`Mountain`][Mountain] ⛰️ -> `Workbench` |
| `sky://command/execute`                      | `ICommandService.executeCommand`               | [`Mountain`][Mountain] ⛰️ -> `Workbench` |

### Bridge Architecture 🏗️

```mermaid
graph LR
    Mountain[Mountain Rust] -->|sky:// channel via SkyEvent| Renderer[Renderer bridge: Tauri / gRPC / browser]
    Renderer --> SkyBridge[SkyBridge installers]
    SkyBridge -->|apply to workbench service| Service[VS Code Workbench service]
    Service -->|onDidChange event fires| Callback[Callback registered by workbench]

    Cocoon[Cocoon ext host] -->|gRPC MainContext relay| Mountain
    SkyBridge -.->|cocoon:request / cocoon:notify| Mountain
    Mountain -.->|sky://configuration/changed| SkyBridge
    Mountain -.->|sky://extensions/installed| SkyBridge
    Mountain -.->|sky://decorations/changed| SkyBridge
    Mountain -.->|sky://comments/threads-changed| SkyBridge
```

### HTML Injection and Webview Input 🔌

`SkyBridge` manages the lifecycle of webview content injection through
`first-set-html` logging. When an extension creates a webview panel, the flow
is:

```mermaid
flowchart TD
    EXT[Extension calls vscode.window.createWebviewPanel()] --> COCOON[Cocoon relays MainContext webview creation through Mountain]
    COCOON --> MOUNTAIN[Mountain owns webview state and creates the Wry webview]
    MOUNTAIN --> SKY[Sky webview sets HTML content]
    SKY --> M[SkyBridge logs: first-set-html applied=method]
    SKY --> S[SkyBridge logs: first-set-html applied=setter]
    SKY --> K[SkyBridge logs: first-set-html applied=skipped]
    M --> MNOTE[content reached real WebviewInput]
    S --> SNOTE[content stored, view not yet parked]
    K --> KNOTE[no parked view available - silent drop]
```

---

## [`Cocoon`][Cocoon] 🦋 Initialization Prelude 🚀

[`Cocoon`][Cocoon] 🦋 is the `Node.js` host of the vanilla `VS Code` extension
host; its default `CocoonInProcess` plan is single-process. Its composition root
is `Element/Cocoon/Source/Bootstrap/Implementation/Cocoon/Main.ts`; it imports
`extensionHostProcess.js` from [`Rest`][Rest] ⛱️ in-process and speaks the
vanilla `RPCProtocol` / `MainContext` / `ExtHostContext` protocol. No separate
`vscode` shim is installed.

### Prelude Sequence 🚀

```text
Cocoon Node.js process starts
    |
    v
Stage 1: Resolve the Rest output
    - Resolves out/vs/workbench/api/node/extensionHostProcess.js via LAND_VSCODE_OUT,
      @codeeditorland/rest/Target/Microsoft/VSCode/out, or sibling Rest/ and
      Static/Application paths
    |
    v
Stage 2: Build InitData
    - Protocol/InitData.ts BuildInitData honors LAND_INIT_DATA_FILE; otherwise
      reads product.json, scans LAND_EXTENSION_DIRS (or Rest extensions/),
      creates storage and log directories, and seeds telemetry identifiers
    |
    v
Stage 3: Open the loopback transport
    - Listens on a Unix socket or Windows named pipe (LAND_EXTHOST_SOCKET /
      PipePath); sets VSCODE_EXTHOST_IPC_HOOK and VSCODE_PARENT_PID
    - Starts the Cocoon Vine gRPC server on 127.0.0.1:${COCOON_GRPC_PORT || 50052}
      beside the socket listener
    |
    v
Stage 4: Import the vanilla extension host
    - Sets _VSCODE_FILE_ROOT and imports extensionHostProcess.js in the same
      process
    |
    v
Stage 5: Handshake and RPC
    - Ready -> InitData -> Initialized -> RPCProtocol
    - Registers MainContext handlers (Relay to Mountain, six authored Native
      bootstrap replies) and the Protocol/Reverse dispatcher
    - Runs $initializeWorkspace, $initializeConfiguration, $startExtensionHost
      and $activateByEvent
    |
    v
Extension host ready for use
```

`MOUNTAIN_GRPC_PORT` (default `50051`) and `COCOON_GRPC_PORT` (default `50052`)
are read in
`Element/Cocoon/Source/Protocol/Relay/Function/Address/RelayAddress.ts` and
`Element/Cocoon/Source/Protocol/Server/Function/Stream/PortNumber.ts`, and are
documented in [EnvironmentVariables][EnvironmentVariables].

### Hosting and Transport Variants 🧭

`Element/Cocoon/Source/Configuration/Variants.ts` maps every hosting and
transport row. `CocoonInProcess` is the default hosting plan and imports the
extension host in-process. `CocoonChild` delegates to `RunChild`, `WebWorker`
runs `RunWorker`, and `Stdio` runs `RunStdio`; `ServerChild` reports External
and `None` logs and returns. `Pipe`, `Bridge`, `InheritedSocket`, `MessagePort`
and `Stdio` are the transport rows.
`Element/Cocoon/Source/Bootstrap/Implementation/Cocoon/Hosting.ts` resolves the
hosting plan and `Element/Cocoon/Source/Protocol/Socket.ts` resolves the
transport plan.

### Loopback Debug Server 🧭

`Element/Cocoon/Source/Debug/Server.ts` starts only when `DebugServer=cocoon` or
`both` (default port `9934`). It exposes `/health`, `/layers`, `/execute`,
`/extensions`, `/commands`, `/command` and `/processes` over `127.0.0.1` only;
`/health` carries the `MainContext` ledger snapshot.

---

## [`Rest`][Rest] ⛱️ Transform Pipeline 🔧

[`Rest`][Rest] ⛱️ compiles the pinned `VS Code` source tree with `OXC` in one
`Rust` process and applies its transforms during compilation; [`Rest`][Rest] ⛱️
owns the compiled tree and the build entry hands work to `Rest Server`.
`Server::Fn` compiles the dependency `src` tree into `out/`, then runs the
carry, transform, generate, place, manifest and extension phases in order before
swapping the staged tree into the final target.

`Rewrite` owns the concrete polyfill contracts:
`Element/Rest/Configuration/Source/Rewrite/Polyfill/FileProtocol.ts` routes
`vscode-file://`, `vscode-userdata://`, `vscode-resource://` and
`vscode-remote://` to [`Mountain`][Mountain] ⛰️'s `file:read` / `file:write` /
`extensions:get` handlers;
`Element/Rest/Configuration/Source/Rewrite/Polyfill/IPCRenderer.ts` installs the
`window.vscode.ipcRenderer` and `window.__IPC_RENDERER__` shims with Tauri
listeners and event mapping;
`Element/Rest/Configuration/Source/Rewrite/Polyfill/Process.ts` installs the
extended renderer `process` object; and
`Element/Rest/Configuration/Source/Rewrite/Polyfill/Telemetry.ts` installs the
`__LAND_POLYFILL_TELEMETRY__` hook. The rewrite passes under
`Element/Rest/Configuration/Source/Rewrite/Pass/` (`Builtin`, `Search`,
`Telemetry`, `ExtHostShim`, `Asset`) and the payload table
(`Element/Rest/Configuration/Source/Rewrite/Shapes/Payload/Table/Payload_Table.rs`,
14 entries, one of them currently disabled) apply the marker- or content-guarded
workbench patches.

`Substitute` places the real provider modules (4 realised contracts across 3
providers: telemetry, both update variants and extension gallery) and runs in
the live watch `Pipeline`; `Server`'s rewritten output includes
`ExtHostShim.Written`. `Element/Rest/Configuration/Source/Server/Polyfill.rs`
bundles the four shell polyfill entries (`Telemetry`, `FileProtocol`,
`IPCRenderer`, `Process`) into `<Target>/rewrite/Polyfill/<Name>.js`.

### Transform Categories 📊

| Transform                           | Purpose                                                          | Applied By                                          |
| ----------------------------------- | ---------------------------------------------------------------- | --------------------------------------------------- |
| `TypeScript` compile                | Transpile the pinned `VS Code` tree to modules                   | `OXC` (`Compiler`)                                  |
| Module resolution rewrite           | Replace `electron` imports and remap platform modules            | `Rewrite::Pass::Builtin`, `Rewrite::Pass::Asset`    |
| `define` / product substitution     | Apply product flavor, defines and product identity               | `Configure`, `Server::Product`                      |
| Provider substitution               | Replace telemetry, update and extension-gallery providers        | `Substitute::Install`                               |
| Workbench payload patches           | Apply marker-guarded workbench/UI payloads                       | `Rewrite::Shapes::Payload`                          |
| Shell polyfill bundles              | Bundle `FileProtocol`, `IPCRenderer`, `Process` and `Telemetry`  | `Server/Polyfill.rs`                                |
| Search / telemetry / ext-host shims | Apply the `Search`, `Telemetry` and `ExtHostShim` rewrite passes | `Rewrite::Pass::Search`, `Telemetry`, `ExtHostShim` |
| Source map chaining                 | Preserve original `VS Code` source maps through transforms       | `Server` (`SourceMaps` flag)                        |

### Disable Gates 🚧

`Disable=true` is the master transform gate: [`Rest`][Rest] ⛱️ skips every
payload and transform, leaving the vanilla tree in place. `DisableUIFixes=true`
skips only the UI/rendering payloads. Both are build-time flags read by
[`Rest`][Rest] ⛱️ and by [`Sky`][Sky] 🌌 (`import.meta.env.Disable`);
[`Sky`][Sky] 🌌 skips its telemetry bridge, [`Wind`][Wind] 🍃 bootstrap and
`SkyBridge` when `Disable=true`.

For a single payload, `Payload_Table::Disabled` lists names that are temporarily
switched off without deleting their definitions; `Payload::Entries()` filters
those names out, so a disabled payload emits neither its program nor its marker.
`PartZIndex` is currently listed there: the injected z-index ladder broke
workbench layering (HTML `.monaco-action-bar` menus rendered behind the
workbench), and its stylesheet now lives in `Program/Payload/PartZIndex.css`,
embedded with `include_str!` by `Shapes/Payload/Entry/Part_Z.rs`. Remove
`"PartZIndex"` from `Disabled` to re-enable it.

### [`Cocoon`][Cocoon] 🦋 `console.*` Replacement 🧩

Production [`Cocoon`][Cocoon] 🦋 diagnostics go through `CocoonDevLog`
(`Element/Cocoon/Source/Services/Dev/Log/Function/CocoonDevLog.ts`), which
writes `[DEV:<TAG>]` lines to `process.stdout` when the tag is enabled, and
through `LandFixLog` (`Element/Cocoon/Source/Utility/Land/Fix/Log.ts`), which
writes `[LandFix:<Tag>]` lines controlled by `Mend`. Both survive the minified
production bundle.

### [`Sky`][Sky] 🌌 Sourcemap Strategy 📦

[`Sky`][Sky] 🌌 emits sibling `.map` files in development (`On=true`) so the
browser profiler and `DevTools` can resolve minified symbols back to original
`TypeScript` source without an inline map. Production builds set
`sourcemap: false` and ship no maps.

---

## Worker Service Worker 🗂️

The [`Worker`][Worker] 🍩 element provides a service worker
(`Element/Worker/Source/Worker.ts`) that caches the workbench shell and its
assets and answers dynamic CSS requests:

### Caching Strategy ⚙️

| Request Type                                        | Strategy        | Cache Name           |
| --------------------------------------------------- | --------------- | -------------------- |
| Navigation (`HTML`)                                 | `Network-first` | `Core-${INCREMENT}`  |
| `/Static/Application/*.css`                         | JS-module stub  | `Asset-${INCREMENT}` |
| `/Static/Application/*` and `Skip=Intercept` assets | `Cache-first`   | `Asset-${INCREMENT}` |
| Non-`GET` requests and the worker script itself     | passthrough     | none                 |

`CORE_PRECACHE` is empty: the workbench is reached through SPA fallback and the
runtime fetch handler caches assets on demand. Activation deletes every cache
not named `Core-${INCREMENT}` or `Asset-${INCREMENT}`.

### Dynamic CSS Interception 🔌

`/Static/Application/*.css` requests are answered with a cached empty JS module
that calls `window._LOAD_CSS_WORKER`:

```mermaid
flowchart TD
    A[JavaScript imports a CSS module] --> B[Service Worker fetch handler]
    B --> C{Request is /Static/Application/*.css}
    C -->|yes| D[Return cached empty JS module]
    D --> D1[Module calls window._LOAD_CSS_WORKER]
    D1 --> D2[_LOAD_CSS_WORKER adds link rel=stylesheet with Skip=Intercept]
    D2 --> E[Service Worker serves CSS cache-first from Asset-*]
    C -->|no| F[Cache-first in Asset-* or network]
```

This enables the `VS Code` `Workbench` and extensions to `import 'styles.css'`
in `JavaScript` modules while leveraging the browser's native `CSS` loading for
proper cascade ordering.

### Service Worker Lifecycle 🚀

```mermaid
sequenceDiagram
    participant Sky as Sky / Workbench page
    participant Worker as Worker service worker
    participant Cache as Cache Storage

    Sky->>Worker: Register /Worker.js at scope /
    Worker->>Cache: install opens Core-${INCREMENT}, skipWaiting()
    Worker->>Worker: activate claims clients and deletes stale Core-*/Asset-*
    Worker->>Worker: fetch intercepts navigations and assets
    Worker-->>Sky: postMessage { Version: "New" } when INCREMENT changed
```

---

## LandFix Diagnostics 🔬

Structured diagnostic logging spans the `Rust` and `TypeScript` processes:

### Diagnostic Tag System 🏷️

| Tag                      | Source                                          | Purpose                                        |
| ------------------------ | ----------------------------------------------- | ---------------------------------------------- |
| `preload-shim`           | [`Wind`][Wind] 🍃 `Preload.ts`                  | Confirms `window.vscode` installation          |
| `[LandFix:Tier]`         | [`Mountain`][Mountain] ⛰️ and [`Wind`][Wind] 🍃 | Runtime tier banner                            |
| `[LandFix:<Tag>]`        | [`Cocoon`][Cocoon] 🦋 `LandFixLog`              | Structured log controlled by `Mend`            |
| `[DEV:<TAG>]`            | [`Cocoon`][Cocoon] 🦋 `CocoonDevLog`            | Tag-filtered dev log controlled by `Trace`     |
| `Mountain.dev.log` lines | [`Mountain`][Mountain] ⛰️ `dev_log!`            | Backend lifecycle, IPC and service diagnostics |

### Runtime Tier Banner 📈

[`Mountain`][Mountain] ⛰️ and [`Wind`][Wind] 🍃 emit tier lines at startup
showing the resolved tier values:

```text
[LandFix:Tier] TierIPC=Mountain
[LandFix:Tier] TierExtensionHost=Process
[LandFix:Tier] TierWebSocket=Disabled
```

[`Mountain`][Mountain] ⛰️ logs one line per key from the generated `Environment`
table (`Element/Mountain/Configuration/Source/LandFixTier.rs`);
[`Wind`][Wind] 🍃 logs its resolved tier set
(`Element/Wind/Source/Utility/Tier.ts`). A mismatch between the lines indicates
env propagation drift.

### Dev-Log File Sink 🗃️

[`Mountain`][Mountain] ⛰️ writes diagnostic output to a structured `dev-log`
file when `Record=1` (or `true`, `yes`, `on`) is set, or in a debug build with
any `Trace` value:

```text
<app_data_dir>/logs/<session stamp>/Mountain.dev.log
```

The `dev-log` captures:

- Process lifecycle events (spawn, crash, exit)
- Service initialization sequence
- `gRPC` connection state changes
- Diagnostic tags from all processes
- Unhandled errors with stack traces

---

## Telemetry Bridge 📊

[`Land`][Land] 🏞️ telemetry is `OTLP`-only and a development opt-in.
[`Mountain`][Mountain] ⛰️, [`Cocoon`][Cocoon] 🦋 and the renderer emit spans;
release builds compile telemetry out. The configuration keys are read from
`.env.Land.Telemetry`. The current overlay sets `Pipe=http://127.0.0.1:4318`,
`Emit=false`, `Capture=false`, `Trace=` (empty) and `Record=0`; the
[`Cocoon`][Cocoon] 🦋 code fallbacks are `Emit=true`, `Capture=true` and
`Trace=all`; [`Sky`][Sky] 🌌's OTel bridge enables export only when both
`Capture` and `Emit` are `true` in its build environment.

| Key       | Current overlay         | [`Cocoon`][Cocoon] 🦋 fallback | Role                                                                                      |
| --------- | ----------------------- | ------------------------------ | ----------------------------------------------------------------------------------------- |
| `Pipe`    | `http://127.0.0.1:4318` | `http://127.0.0.1:4318`        | `OTLP` HTTP collector endpoint                                                            |
| `Emit`    | `false`                 | `true`                         | `OTLP` exporter toggle                                                                    |
| `Capture` | `false`                 | `true`                         | Master telemetry kill switch; `Capture=false` stops `OTLP` everywhere                     |
| `Trace`   | (empty)                 | `all`                          | Span/element filter                                                                       |
| `Record`  | `0`                     | `0`                            | Gates [`Mountain`][Mountain] ⛰️'s dev-log file sink (`Record=1` opens `Mountain.dev.log`) |

[`Cocoon`][Cocoon] 🦋's `ReadConfiguration`
(`Element/Cocoon/Source/Telemetry/Configuration/Function/ReadConfiguration.ts`)
treats `Emit` as `Emit AND Capture AND NODE_ENV !== "production"`; span
timestamps are Unix-epoch nanoseconds (`Date.now() * 1_000_000`).

```mermaid
flowchart TD
    Emit[Process or renderer emits telemetry span] --> Check{Emit AND Capture AND not production}
    Check -->|OTLP enabled| OTLP[POST resourceSpans to Pipe/v1/traces]
    Check -->|disabled| Drop[Silently drops event]
```

### [`Mountain`][Mountain] ⛰️ Telemetry 📈

[`Mountain`][Mountain] ⛰️'s telemetry layer sends spans from `Rust` directly to
the `OTLP` collector through the host-neutral `Console::Telemetry` pipe
(`Console::Telemetry::Emit::Traces::Span_Gated`). Its build-time constants live
in
`Element/Mountain/Configuration/Source/Binary/Build/Support/Telemetry/Constants.rs`.

### Telemetry Kill Switch ⚙️

`Capture=false` is the master telemetry kill switch shared across
[`Mountain`][Mountain] ⛰️, [`Cocoon`][Cocoon] 🦋, [`Sky`][Sky] 🌌 and the build;
`Emit=false` disables the exporter side independently. [`Mountain`][Mountain] ⛰️
bakes its telemetry constants at compile time from `.env.Land.Telemetry`;
[`Cocoon`][Cocoon] 🦋 reads the same keys from its environment.
`NODE_ENV=production` disables [`Cocoon`][Cocoon] 🦋 export, and release builds
compile telemetry out. `Disable=true` is a separate build-time gate for
[`Rest`][Rest] ⛱️ transforms and [`Sky`][Sky] 🌌 bootstrap (see
[Disable Gates](#disable-gates)).

---

## Polyfill Lifecycle 🔄

The startup sequence coordinates all polyfill layers:

```mermaid
sequenceDiagram
    participant WebView as Tauri WebView
    participant Worker as Service Worker
    participant Preload as Wind Install
    participant Bridge as SkyBridge
    participant Bundle as Rest Workbench Bundle
    participant Mountain as Mountain

    WebView->>Worker: Register /Worker.js at scope /
    Worker->>Worker: install opens Core-${INCREMENT}, skipWaiting()
    Worker->>Worker: activate claims clients and deletes stale caches
    Worker->>Worker: fetch intercepts navigations and assets

    WebView->>Preload: import ./Wind/Preload.js and await Ready
    Preload->>Preload: ResolveConfiguration via MountainGetWorkbenchConfiguration
    Preload->>Preload: Install window.vscode and process
    Preload-->>WebView: window.__WIND_PRELOAD_READY__ = true

    WebView->>Bridge: InstallSkyBridge()
    Bridge->>Bridge: Register sky:// listeners through the renderer bridge

    WebView->>Bundle: Load Rest workbench bundle
    Bundle->>Bundle: Run Rest shell polyfills (FileProtocol, IPCRenderer, Process, Telemetry)
    Bundle->>Mountain: Workbench IPC through the host seam
    Bridge-->>WebView: sky:// events applied to workbench services
```

### Polyfill Disable Flag ⚙️

`Disable` is a build-time flag read by [`Rest`][Rest] ⛱️ and [`Sky`][Sky] 🌌:

- `Disable=true` - [`Rest`][Rest] ⛱️ skips every payload and transform;
  [`Sky`][Sky] 🌌 skips its telemetry bridge, [`Wind`][Wind] 🍃 bootstrap and
  `SkyBridge`
- `Disable=false` (default) - normal transform and shim installation

`DisableUIFixes=true` skips only the UI/rendering payloads. `.env.Land.Sample`
ships `Disable=false`; `.env.Land.Diagnostics.Sample` documents the switch.
Selective per-layer bypass is not implemented.

---

## Global Namespace 🧹

Each shim owns a small, explicit set of globals and claims an idempotence guard
so a second install is a no-op:

```typescript
window.preloadGlobals; // Wind Install
window.vscode; // Wind Install and Rest shell polyfills
window.__WIND_PRELOAD_READY__; // Wind Install
window.__IPC_RENDERER__; // Rest IPCRenderer polyfill
window.__FILE_PROTOCOL_SHIM_INSTALLED__; // Rest FileProtocol polyfill
window.__PROCESS_POLYFILL_INSTALLED__; // Rest Process polyfill
```

`window.vscode.ipcRenderer` forwards to `window.__IPC_RENDERER__`, and serving
the extension-host handshake sets `globalThis.__LAND_EXTHOST_SHIM__` so
workbench patches know the shim cannot answer extension-host RPC.
`globalThis.__LandTiers` carries the resolved tier set.

---

## Related Documentation 📋

- [Architecture][Architecture] - System architecture
- [EditorCore][EditorCore] - [`Wind`][Wind] 🍃 service layer and workbench
  adaptation
- [BuildPipeline][BuildPipeline] - Build pipeline
- [RustInfrastructure][RustInfrastructure] - `Rust` backend components
- [InterComponentProtocol][InterComponentProtocol] - `gRPC` protocol
- [EnvironmentVariables][EnvironmentVariables] - Environment variable
  definitions
- [VSCode-API-Coverage-Matrix][VSCodeAPICoverageMatrix] - API support status
- [Workflow/CreatingAndInteractingWithAWebviewPanel][WorkflowCreatingAndInteractingWithAWebviewPanel]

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
[Water]: https://github.com/CodeEditorLand/Water
[EnvironmentVariables]:
	https://github.com/CodeEditorLand/Land/blob/Current/Documentation/GitHub/EnvironmentVariables.md
[Architecture]:
	https://github.com/CodeEditorLand/Land/blob/Current/Documentation/GitHub/Architecture.md
[EditorCore]:
	https://github.com/CodeEditorLand/Land/blob/Current/Documentation/GitHub/EditorCore.md
[BuildPipeline]:
	https://github.com/CodeEditorLand/Land/blob/Current/Documentation/GitHub/BuildPipeline.md
[RustInfrastructure]:
	https://github.com/CodeEditorLand/Land/blob/Current/Documentation/GitHub/RustInfrastructure.md
[InterComponentProtocol]:
	https://github.com/CodeEditorLand/Land/blob/Current/Documentation/GitHub/InterComponentProtocol.md
[VSCodeAPICoverageMatrix]:
	https://github.com/CodeEditorLand/Land/blob/Current/Documentation/GitHub/VSCode-API-Coverage-Matrix.md
[WorkflowCreatingAndInteractingWithAWebviewPanel]:
	https://github.com/CodeEditorLand/Land/blob/Current/Documentation/GitHub/Workflow/CreatingAndInteractingWithAWebviewPanel.md
