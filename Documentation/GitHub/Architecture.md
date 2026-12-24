# Land System Architecture

> [!IMPORTANT] **Current architecture (supersedes the details below).** Where
> this document and the source disagree, the source wins.
>
> - **17 Elements**: `Air`, `Cache`, `Cocoon`, `Common`, `Echo`, `Exchange`,
>   `Grove`, `Maintain`, `Mist`, `Mountain`, `Rest`, `SideCar`, `Sky`, `Vine`,
>   `Water`, `Wind`, `Worker`. There is no `Output` Element - `Rest` owns the
>   compiled VS Code tree.
> - **Cocoon**: single-process `Node.js` host of the vanilla VS Code
>   `extensionHostProcess.js` from `Rest` (`RPCProtocol` / `MainContext` /
>   `ExtHostContext`). No Effect-TS `vscode` shim and no child-process spawn
>   (`LAND_EXTHOST_CHILD` is gone). `MainContext` has 565 methods: all `Relay`
>   (`RELAY_COUNT` 565, `UPSTREAM_COUNT` 0; six authored `Native` bootstrap
>   overrides) with `Passthrough` fallback on Mountain `-32601`/`Unimplemented`.
>   Reverse calls dispatch through `Protocol/Reverse.ts`; `InitData` is read
>   from `LAND_INIT_DATA_FILE` when Mountain supplies it.
> - **Grove**: `Rust`/`WASM` extension host (`Wasmtime` sandbox) providing the
>   `extension-host` capability; not a store.
> - **Exchange**: the Element-agnostic export plane; scans each Element's
>   Composite assembly as source, projects `Composite::Vocabulary::Export::Export::Struct` records, resolves
>   `Requires`/`Provides` and publishes the `Store::Interface::Export` family.
> - **Wind**: `Electron`→`Tauri` compatibility layer; dropped its generated
>   `SurfaceTable.ts` / `Module.ts` tree (`Sky` resolves its workbench surface
>   locally).
> - **Sky**: 10 shells, one shared `CSP.ts`, `SkyBridge` with 182 `sky://`
>   channels in the generated `SkyChannels.ts` (excluded from CI for now).
> - **Water**: emits Mountain's `Configuration/Generated/Water/` tree and the
>   Vine and Cocoon `Configuration/Generated` trees; `SurfaceTree::Elements()`
>   is empty at HEAD.
> - **Maintain**: `Rust` CLI verbs; no `.sh` scripts except each Element's
>   `prepublishOnly.sh`.
> - **Telemetry**: `OTLP`-only, dev opt-in. `PostHog` is decommissioned - any
>   `PostHog*` variables or mentions below are historical and inert.
> - **Vine** gRPC: loopback + token + optional TLS. **Builds**: single-Variant,
>   `Maintain Build --Variant <name>`.

The complete system architecture of the **Land** code editor. It covers the
process model, inter-component communication patterns, component
responsibilities, and the layered design that enables multi-process operation on
`macOS`, `Windows`, and `Linux`.

Each section states its own context and can be read on its own. Mappings are
given as tables, flows as diagrams, and every subsystem carries a short snippet
drawn from the real source tree.

---

**Table of Contents**

1. [Process Model](#process-model)
2. [Component Map](#component-map)
3. [IPC Architecture](#ipc-architecture)
4. [Service Layer Design](#service-layer-design)
5. [Tier-Gated Implementation](#tier-gated-implementation)
6. [Data Flow Patterns](#data-flow-patterns)
7. [Shim Interception Layer](#shim-interception-layer)
8. [Related Documentation](#related-documentation)

---

## Process Model 🏗️

**Land** operates as a multi-process application with three concurrent
processes:

| Process        | Element        | Language                 | Purpose                                                                                    |
| -------------- | -------------- | ------------------------ | ------------------------------------------------------------------------------------------ |
| Native Backend | `Mountain`     | `Rust` (`Tauri`)         | Application lifecycle, OS operations, `gRPC` server, process supervision (`Air`, `Cocoon`) |
| Extension Host | `Cocoon`       | `TypeScript` (`Node.js`) | Vanilla VS Code extension host (in-process), `MainContext` `Relay` to `Mountain`           |
| UI Renderer    | `Wind` + `Sky` | `TypeScript` (WebView)   | Editor UI rendering, workbench services, `Astro` page composition                          |

A fourth optional process, the background daemon (`Air`), runs as a persistent
sidecar for updates and indexing.

### Routing Between Processes 🌐

The `TierIPC` environment variable controls whether `Wind` routes IPC through
`Mountain` (default), fall back to `Cocoon` on miss (`NodeDeferred`), or bypass
`Mountain` entirely (`Node`).

Per-subsystem overrides (`TierTerminal`, `TierSCM`, `TierAuth`, etc.) allow
independent routing per channel. See
[EnvironmentVariables.md](https://github.com/CodeEditorLand/Land/tree/Current/Documentation/GitHub/EnvironmentVariables.md).

**`.env.Land`**

```sh
TierIPC=Mountain
```

> [!NOTE]
>
> **TierIPC note:** The `TierIPC` environment variable is read at runtime, so
> this default can be changed without a rebuild.

### Process Topology 🗺️

```mermaid
graph TB
    subgraph Mountain["Mountain (Native Backend - Rust/Tauri)"]
        AppState["AppState<br/>(Configuration, Extensions, Workspace)"]
        GRPC["gRPC Server<br/>(Vine protocol, port 50051)"]
        ProcMgr["Process Manager<br/>(Cocoon, Air sidecar launch)"]
        TauriCmd["Tauri Commands<br/>(IPC handler registration)"]
        TauriEvt["Tauri Events<br/>(push to WebView)"]
        FileSys["File System<br/>(native tokio implementation)"]
    end

    subgraph Cocoon["Cocoon (Extension Host - Node.js sidecar)"]
        ExtHost["Extension Host<br/>vscode API shim"]
    end

    subgraph WindSky["Wind + Sky (UI WebView - Astro + Effect)"]
        Wind[Wind Service Layer<br/>Effect-TS ~40 services]
        Sky[Sky UI Layer<br/>Astro pages + SkyBridge]
    end

    subgraph Air["Air (Background Daemon - Rust)"]
        AirSvc["Update, Index,<br/>Crypto, Health"]
    end

    Mountain -- "gRPC (Vine.proto) port 50052" --> Cocoon
    Cocoon -- "gRPC (Vine.proto) port 50051" --> Mountain
    Mountain -- "Tauri invoke/event" --> WindSky
    WindSky -- "Tauri invoke" --> Mountain
    Mountain -- "gRPC port 50053" --> Air
    Air -- "gRPC port 50053" --> Mountain
    Wind --> Sky
```

## Component Map 🗺️

Every Element is its own repository under the `CodeEditorLand` organisation and
is vendored into
[Element/](https://github.com/CodeEditorLand/Land/tree/Current/Element) as a
submodule.

### Rust Components (Native) 🦀

| Component    | Crate Type       | Role                                                                                                                                                                                                                                                                                                                                                                                            |
| ------------ | ---------------- | ----------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- |
| **Common**   | Library          | Abstract trait definitions, `ActionEffect` system, DTOs, error types. Foundation layer with zero concrete implementations. All service interfaces (`IFileService`, `IConfigurationService`, etc.) are defined here as async traits.                                                                                                                                                             |
| **Echo**     | Library          | Bounded work-stealing task scheduler. Implements priority-based scheduling (`High`/`Normal`/`Low`) with lock-free deques (`crossbeam-deque`). Core execution engine for `Mountain`'s async workloads.                                                                                                                                                                                           |
| **Mountain** | Binary (`Tauri`) | Primary native application. Implements every trait from `Common`. Hosts the `gRPC` server (`Vine` protocol), manages `AppState`, dispatches `Tauri` commands, orchestrates sidecar lifecycle, owns OS-level capabilities (file system, terminal PTY, clipboard, dialogs).                                                                                                                       |
| **Mist**     | Library + Binary | Local DNS server for `*.editor.land` resolution. Authoritative DNS for the private zone; resolves all subdomains to `127.0.0.1`. Implements forward allowlisting for controlled external domain access. Used by `Mountain` and `Air` for network isolation.                                                                                                                                     |
| **Air**      | Binary           | Background daemon. Runs as a persistent sidecar managed by `Mountain`. Handles: update downloads and verification, file indexing and search, cryptographic signing and authentication, background asset downloading, health monitoring, metrics collection. Communicates via `gRPC` on port `50053`.                                                                                            |
| **Rest**     | Binary + Library | High-performance `TypeScript` compiler built on `OXC` (Oxidation Compiler). Replaces `esbuild`'s `TypeScript` loader with a `Rust`-powered `OXC` pipeline, producing VS Code-compatible output at 2-3x speed improvement. Handles decorators, class field transformations, `JSX`. Owns the compiled VS Code tree (`extensionHostProcess.js`, workbench bundle) that `Cocoon` and `Sky` consume. |
| **Exchange** | Binary + Library | Element-agnostic export plane. Scans each Element's `Configuration/Source/Assembly.rs` as source, projects `Composite::Vocabulary::Export::Export::Struct` records, resolves `Requires`/`Provides` and publishes the `Store::Interface::Export` family; never imports another Element's crate.                                                                                                                                         |
| **Grove**    | Library + Binary | Native `Rust`/`WASM` extension host. Provides a sandboxed environment via `WASMtime` for running `WASM`-compiled VS Code extensions. Shares the same VS Code API surface as `Cocoon`. Supports `gRPC`, IPC, and `WASM` host function transport strategies.                                                                                                                                      |
| **SideCar**  | Library          | Vendored runtime binary management. Packages exact `Node.js` binaries per target triple (`aarch64`/`x86_64` for `macOS`/`Linux`/`Windows`). Provides download, caching, version resolution, and `Git LFS` management. Consumed at `Mountain` build time.                                                                                                                                        |
| **Vine**     | Protocol Library | gRPC protocol definitions for all inter-process communication. Defines `Vine.proto` - the service contracts used between `Mountain` (port 50051) and `Cocoon` (port 50052), and between `Mountain` and `Air` (port 50053). Compiled stubs are consumed by every Element that speaks `gRPC`.                                                                                                     |

#### Common: the trait foundation

**`Common/Source/FileSystem/FileSystemReader.rs`**

```rust
#[async_trait]
pub trait FileSystemReader: Environment + Send + Sync {
	async fn ReadFile(&self, Path:&PathBuf) -> Result<Vec<u8>, CommonError>;
}
```

> [!NOTE]
>
> `Common` declares the contract only; `Mountain` supplies the `tokio`-backed
> implementation.

#### Echo: priority scheduling

**`Echo/Source/Task/Priority.rs`**

```rust
pub enum Priority {
	High,
	Normal,
	Low,
}
```

> [!NOTE]
>
> Scheduler order follows this enum, so `High` work never queues behind
> indexing.

#### Vine: the wire contract

**`Vine/Proto/Vine.proto`**

```proto
service MountainService {
  rpc ProcessCocoonRequest(GenericRequest) returns (GenericResponse);
  rpc SendCocoonNotification(GenericNotification) returns (Empty);
  rpc CancelOperation(CancelOperationRequest) returns (Empty);
  rpc OpenChannelFromCocoon(stream Envelope) returns (stream Envelope);
}

service CocoonService {
  rpc ProcessMountainRequest(GenericRequest) returns (GenericResponse);
  rpc SendMountainNotification(GenericNotification) returns (Empty);
  rpc CancelOperation(CancelOperationRequest) returns (Empty);
  rpc OpenChannelFromMountain(stream Envelope) returns (stream Envelope);
}

service RendererService {
  rpc Call(GenericRequest) returns (GenericResponse);
  rpc Notify(GenericNotification) returns (Empty);
  rpc Cancel(CancelOperationRequest) returns (Empty);
  rpc OpenStream(stream Envelope) returns (stream Envelope);
  rpc Watch(GenericNotification) returns (stream Envelope);
}
```

> [!NOTE]
>
> Both a unary call and a bidirectional stream are declared, which is why the
> same port carries requests and pushed events. `MountainService` and
> `CocoonService` expose four generic RPCs each and `RendererService` exposes
> the five generic renderer RPCs (`Call`/`Notify`/`Cancel`/`OpenStream`/
> `Watch`); per-method typed RPCs were pruned, and the retained typed handler
> modules under `Mountain/Configuration/Source/RPC/CocoonService/` (`Auth`,
> `Debug`, `FileSystem`, `Output`, `SCM`, `Task`, `Terminal`, `TreeView`,
> `Window`, `Workspace`) are unreachable legacy reference only. The `Command`,
> `Extension`, `Provider`, `Save`, `Secret` families and `Initialization`'s
> `InitExtensionHost`/`InitialHandshake` were removed. The only typed handlers
> with a live caller are `Initialization::CancelOperation` (the
> `cancel_operation` RPC) and `Terminal::ResizeTerminal` (the `terminal.resize`
> notification).

### TypeScript Components (Web / Node.js) 📜

| Component  | Framework             | Role                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                  |
| ---------- | --------------------- | ----------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- |
| **Cocoon** | `Node.js` + `ESBuild` | `Node.js` extension host sidecar. Hosts the vanilla VS Code `extensionHostProcess.js` from `Rest` in-process (no child spawn, no Effect-TS runtime). `MainContext` methods are `Relay`ed to `Mountain`'s `Vine.CocoonService/ProcessMountainRequest` (565 methods, 0 `Upstream`; six authored `Native` bootstrap replies); Mountain `-32601`/`Unimplemented` becomes `Passthrough` (`undefined`). `Protocol/Reverse.ts` dispatches Mountain/Sky reverse calls into the ext-host proxies. `InitData` is read from `LAND_INIT_DATA_FILE` when Mountain supplies it. Extension dependencies are activated in topological order with a cycle guard.                                                                                                                                                                                                                                                       |
| **Wind**   | `TypeScript` + `Vite` | Renderer-side `Electron` → `Tauri` compatibility layer: installs `window.vscode` (`Preload.ts`), implements `IMainProcessService`/`IChannel` over `MountainIPCInvoke` (`TauriMainProcessService.ts`), routes channel prefixes by tier (`Mountain`, `Node`/`NodeDeferred` via `cocoon:request`, `WebSocket`), and dropped its generated `SurfaceTable.ts` / `Module.ts` tree (`Sky` resolves its workbench surface locally). The optional shim layer (`TierShim`) defaults to `None`.                                                                                                                                                                                                                                                                                                                                                                                                                  |
| **Sky**    | `Astro` + `Vite`      | UI component layer. Renders the editor interface (editor, sidebar, activity bar, status bar, panels) using `Astro` pages. Loads the VS Code workbench from `@codeeditorland/rest` and bridges `Tauri` events through `SkyBridge` (per-domain installers in `Source/Function/Sky/Bridge/`).                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                            |
| **Rest**   | `Rust` (`OXC`)        | Owns the compiled VS Code tree (`@codeeditorland/rest`): compiles the pinned VS Code source, places provider modules (`Substitute::Install` for telemetry, update and gallery, now 4 realised contracts across 3 providers), rewrites upstream URLs and polyfill seams (`FileProtocol` -> `extensions:get`/`file:read`, `IPCRenderer` Tauri listeners/event mapping, `Process` nativeHost commands, `Search` cache clear, host-aware `Webview` `BlobScript`/CSP, `CELExposeAccessor` with `OutputChannelRegistry`/`Decorations` aliases, `ModuleBootstrap` MessagePort pair), and derives fact/model data. The compiler's `Build::Fn` does real compilation with `Walk` fixes, `Mangle`/`StripComments`/`Minify` flags and extension user roots; `Substitute::Install` runs in the live watch pipeline and `Server Rewritten` includes `ExtHostShim.Written`. Consumed by `Cocoon`, `Sky` and `Wind`. |
| **Worker** | `ESBuild`             | Service worker implementation. Provides asset caching (network-first for navigation, cache-first for static assets), offline support, and dynamic CSS loading. Intercepts JS imports of CSS files and responds with JS modules that trigger `<link>` tag injection.                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                   |

#### Sky: the bridge surface

**`Sky/Source/Function/Sky/Bridge.ts`**

```ts
// Sky/Source/Function/Sky/Bridge.ts        1024 lines
// Sky/Source/Function/Sky/Bridge/*.ts        27 modules
```

> [!NOTE]
>
> The bridge entry point delegates to per-domain installers such as
> `InstallScm.ts` and `InstallWebView.ts` rather than holding all wiring in one
> file.

---

## IPC Architecture 🔌

### Inter-Process Communication Matrix 🌐

| Source              | Sink         | Protocol              | Transport        | Port    |
| ------------------- | ------------ | --------------------- | ---------------- | ------- |
| `Mountain`          | `Cocoon`     | `gRPC` (`Vine.proto`) | TCP (localhost)  | `50052` |
| `Cocoon`            | `Mountain`   | `gRPC` (`Vine.proto`) | TCP (localhost)  | `50051` |
| `Mountain`          | `Air`        | `gRPC`                | TCP (localhost)  | `50053` |
| `Wind`/`Sky`        | `Mountain`   | `Tauri` Commands      | IPC (in-process) | N/A     |
| `Mountain`          | `Wind`/`Sky` | `Tauri` Events        | IPC (in-process) | N/A     |
| `Cocoon` extensions | `Mountain`   | `gRPC` (via `Cocoon`) | TCP (localhost)  | `50051` |

**`.env.Land`**

```sh
NetworkMountainPort=50051
NetworkCocoonPort=50052
```

> [!NOTE]
>
> Both ports are overridable, which is how parallel development sessions avoid
> colliding.

### Request Flow for UI Operations 📊

All requests from the user interface follow a consistent flow through the
system:

```mermaid
sequenceDiagram
    participant Sky as Sky UI (Astro)
    participant Wind as Wind (Effect-TS Services)
    participant Mountain as Mountain (Rust Backend)
    participant Cocoon as Cocoon (Extension Host)

    User->>Sky: User action (click, keypress)
    Sky->>Wind: Invoke Wind service
    Wind->>Wind: Effect-TS service logic
    Wind->>Mountain: Tauri invoke() command

    alt Requires extension
        Mountain->>Cocoon: gRPC request (Vine protocol)
        Cocoon->>Cocoon: Extension processes via vscode API shim
        Cocoon-->>Mountain: gRPC response
    end

    Mountain-->>Wind: Tauri command response / event
    Wind-->>Sky: State update
    Sky-->>User: UI renders change
```

### Protocol Layers 🌐

**Land**'s IPC uses three distinct protocol layers:

1. **`Tauri` Commands (request-response):** `Wind` invokes `Mountain` handlers
   through `@tauri-apps/api` `invoke()`. Each command maps to a registered
   `Rust` handler in `Mountain`.
    - Used for: file read/write, configuration get/set, dialog open, terminal
      operations

2. **`Tauri` Events (push from Mountain):** `Mountain` emits events that `Wind`
   listens to.
    - Used for: configuration change notifications, extension activation
      signals, terminal output streaming

3. **`gRPC` (bidirectional streaming):** `Mountain` and `Cocoon` communicate via
   protocol buffers over `gRPC`. The service contracts are defined in
   `Vine.proto`.
    - Used for: `MainContext` `Relay` calls
      (`Vine.CocoonService/ProcessMountainRequest`), reverse calls
      (`ProcessCocoonRequest`), command execution, language feature requests
      (hover, completion, definition), webview panel communication. All of these
      travel through the generic RPCs or the `Envelope` stream; renderer traffic
      uses `RendererService`'s five generic RPCs. The typed per-method RPCs were
      pruned, and the typed handler modules under
      `Mountain/Configuration/Source/RPC/CocoonService/` are legacy reference.
    - Extension-host startup itself is a socket handshake (`Ready` →
      `Initialized` → `RPC`): Mountain writes `CocoonInitData.json` and passes
      it as `LAND_INIT_DATA_FILE`; it is not an `Initialize` gRPC call.

**`Wind/Source/IPC/Channel.ts`**

```ts
const { default: Channels } = await import("./Channel.js");
IPCService.invoke(Channels.ExtensionsInstall)([VsixPath]);
```

> [!NOTE]
>
> Wire strings live in one registry that mirrors the `Channel` enum in
> [Common](https://github.com/CodeEditorLand/Common/tree/Current/Source/IPC).

### TierIPC Routing ⚙️

`Wind` supports three routing modes, selected by the `TierIPC` environment
variable:

| Value          | Behaviour                                                                                      |
| -------------- | ---------------------------------------------------------------------------------------------- |
| `Mountain`     | All IPC calls route to `Mountain` Tauri backend (default)                                      |
| `NodeDeferred` | `Mountain` first; falls back to `Cocoon` `cocoon:request` bridge on miss or `undefined` return |
| `Node`         | All calls route to `Cocoon` Node.js process via `cocoon:request` bridge                        |

Per-subsystem tier variables (`TierTerminal`, `TierSCM`, `TierDebug`,
`TierLanguageFeatures`, `TierAuth`, `TierTasks`, etc.) override `TierIPC` for
individual channel prefixes.

For example, `TierTasks=Node` and `TierAuth=Node` are the defaults even when the
global `TierIPC=Mountain`, because those handlers live in Cocoon's extension
host.

This is a runtime switch - no rebuild required. Set in `.env.Land` as
`TierIPC=NodeDeferred` to enable gradual migration of handlers to `Cocoon`.

**`.env.Land`**

```sh
TierTerminal=Mountain
TierTasks=Node
TierAuth=Node
```

> [!NOTE]
>
> Two subsystems already opt out of the `Mountain` default in the shipped
> configuration.

---

## Service Layer Design 🧩

### Common Trait Architecture (Rust side) 🧩

The `Common` crate defines application capabilities as abstract async traits.
Each trait represents a domain:

```text
Common::Interface
    +-- FileSystem (read, write, watch, stat, mkdir, readdir)
    +-- Configuration (get, set, has, inspect, onDidChange)
    +-- Terminal (create, write, resize, onData)
    +-- Clipboard (read, write, readText, writeText)
    +-- Dialog (open, save, message)
    +-- Window (show, focus, maximize, minimize, close)
    +-- ExtensionManagement (scan, install, uninstall, list)
    +-- Process (spawn, kill, onExit)
```

`Mountain` implements every trait with concrete `Rust` implementations. `Cocoon`
and `Wind` never implement these traits directly - they call `Mountain`'s
implementations through IPC.

### Wind Effect-TS Service Architecture (UI side) 🧩

`Wind` recreates the VS Code workbench service architecture using `Effect-TS`.
Each service follows a consistent module structure:

```mermaid
graph LR
    subgraph Service["Service Module Structure"]
        Define[Define.ts<br/>Effect-TS Tag]
        Implement[Implement.ts<br/>Tauri-backed Layer]
        Problem[Problem.ts<br/>Typed Error]
        Define --> Implement
        Define --> Problem
    end

    subgraph Layers["Layer Stacks"]
        TauriLive["TauriLiveLayer<br/>(production)"]
        ElectronLive["ElectronLiveLayer<br/>(Electron variant)"]
        TestLayer["TestLayer<br/>(mock services)"]
    end

    subgraph Services["~40 Services"]
        IPC["IPC"]
        Config["Configuration"]
        Editor["Editor"]
        Files["Files"]
        Terminal["Terminal"]
        Clip["Clipboard"]
        Dialog["Dialog"]
        Srch["Search"]
    end

    Services --> Define
    Implement --> TauriLive
    Implement --> ElectronLive
    Implement --> TestLayer
    TauriLive --> Sky[Consumed by Sky UI]
```

Services compose into Layer stacks:

| Layer                 | Components                   | Purpose                                                |
| --------------------- | ---------------------------- | ------------------------------------------------------ |
| **TauriLiveLayer**    | All production services      | Used in `Tauri` WebView for development and production |
| **ElectronLiveLayer** | Electron-compatible services | Used for Electron workbench variant                    |
| **TestLayer**         | Mock implementations         | Used in extension test runner                          |

### Cocoon Bootstrap and Extension Architecture 🚀

`Cocoon`'s bootstrap is lean async - plain `async`/`await` functions with no
`Effect-TS` runtime overhead. Stages run sequentially in this order:

1. **Environment** - validate Node version, platform, architecture
2. **Configuration** - resolve `MOUNTAIN_GRPC_PORT` (50051) and
   `COCOON_GRPC_PORT` (50052) from env
3. **RPCServer** - bind Cocoon's own gRPC server on port 50052 **first**, before
   attempting to connect to `Mountain`. This prevents `Mountain`'s 30-second
   gRPC connection budget from expiring while `Cocoon`'s port is still unbound.
4. **ModuleInterceptor** - install the VS Code module shim
5. **MountainConnection** - connect to `Mountain` gRPC at port 50051 with
   exponential-backoff retry (3 TCP probes, 5 connection attempts)
6. **Extensions** - activate all enabled extensions (concurrency 8)
7. **HealthCheck** - verify all services are operational

Extension dependencies are activated in topological order with an `InProgress`
Set cycle guard to prevent circular-dependency deadlocks.

**`Cocoon/Source/Bootstrap/Implementation/Cocoon/Main.ts`**

```ts
"[CocoonMain] Stage failed: " + stage.stageName + "\n",
```

> [!NOTE]
>
> Each stage reports by name, so a startup failure log points at the exact stage
> that aborted.

### Extension-Host Boundary: Relay and Reverse 🔀

`Cocoon` no longer ships a `vscode` API shim or a per-call tier router. The
vanilla extension host from `Rest` runs in-process; every `MainContext` method
is classified by the Water-generated table as `Relay` (565 methods, 0
`Upstream`; six authored `Native` bootstrap replies). A `Relay` call is
forwarded by `Cocoon/Source/Protocol/Relay.ts` to `Mountain`'s
`Vine.CocoonService/ProcessMountainRequest` using the shape-aware `RelayMethod`
/ `RelayParameters` normalization. A Mountain
`-32601`/`Unimplemented`/`Method ... not found` reply is recorded as
`Passthrough` and resolves `undefined`; any other failure records `Relay:Failed`
and propagates.

Calls in the other direction (Sky/Mountain -> ext host) go through the
`cocoon:notify` / `cocoon:request` IPC bridges and
`Cocoon/Source/Protocol/Reverse.ts`, which maps `webview.*` (including
`webview.deserialize`), `progress.cancel`, `configuration.changed`,
`configuration.change`, `$deltaWorkSpaceFolders`, `$activateByEvent`,
`$deltaExtensions`, `tree.handleDrag`/`handleDrop`/`releaseDragOperation`,
`scm.provideOriginalResource`/`provideHistoryItems`/`provideArtifactGroups`/
`provideArtifacts`/`validateInput`, `ExtHostCustomEditors$onSaveCustomDocument`/
`resolveCustomEditor`, `debug.focusStackFrame`, `$fileWatcher:event`,
`decorations.provide`, `uri.handle`, the debug configuration/adapter/session
routes, `test.*`, `quickInput.*`, `fs.*` and the language-feature
`$provide*`/`$prepare*` set onto the hosted ext-host proxies, along with the
auth-provider/MCP transport routes, notebook serializer/status-bar routes, LM
binary chat buffers and dual-shape paste/drop, hierarchy and
semantic-token-release language-feature routes. The grouped low-frequency
callbacks are: status-bar static entries, output `$setVisibleChannel` (with a
Mountain `OutputProvider` reveal/close sender), share/canonical-URI providers,
webview `$onMissingCsp`, native window-handle changes, workspace folder
locations and text-search results, task
`$resolveTask`/`$resolveVariables`/`$findExecutable`/`$jsonTasksSupported` and
problem-matcher start/end notifications, each with its `ExtHost*$*`/
`ExtHostTaskService$*` alias. Senders exist for the status-bar static entries
(startup replay from `StatusBarProvider`), output visibility (`OutputProvider`
reveal/close/dispose reporting the remaining visible channel), webview
`$onMissingCsp` (`WebviewProvider` HTML scan),
`$onDidChangeActiveNativeWindowHandle` (`Binary/Main/AppLifecycle/Close.rs`
focus events), `$acceptWorkspaceFolderLocations` (workspace
`getWorkspaceFolderLocations` and folder updates) and task problem-matcher
start/end for local tasks that declare matchers. `$provideCanonicalUri` has a
Mountain sender (`WorkspaceProvider.ProvideCanonicalUri`, invoked by
`IsResourceTrusted` for non-`file` schemes); `$handleTextSearchResult`,
`$provideShare`, `$resolveTask`, `$resolveVariables`, `$findExecutable` and
`$jsonTasksSupported` still have no Mountain sender and document the missing
backend in their owning modules. Edit-session-identity senders exist
(`AnnounceWorkspaceFolderIdentity` sends `$onWillCreateEditSessionIdentity`,
`$getEditSessionIdentifier` and `$provideEditSessionIdentityMatch` on folder
additions), comments viewlet exposure/seed/active-thread wiring
(`ICommentService` in `CELExposeAccessor` + `InstallComments`), terminal
shell-integration nonce injection and nonce-matched `isTrusted`
(`TerminalProvider` + `InstallProgressTerminalWorkSpace`), AI settings-search
cancellation (`startAiSettingsSearch` `{ cancel: true, searchId }` during or
between provider calls; the in-flight provider call is aborted through a watch
signal -> Vine `SendRequest::Cancellable` -> `CancelOperation` -> Cocoon
`CancellationTokenStub`), editor-inset view-zone paint through the exposed
`IWebviewService` (`InstallEditorOperations`), the quick-input
`sky://quickpick/hide` / `sky://input-box/hide` channels (the `sky://` catalog
holds 182 wires, including the four `sky://notebook/kernel-*` wires) and the
per-method `ReverseAudit` allowlist (`WorkbenchOnlyReasons` empty; 15 files / 77
methods in `WorkbenchOnlyFileMethods`). Webview serializer options are stored on
the registration (`WebviewProvider` records the forwarded `Options` and emits
them on `sky://webview/registerSerializer`; the Common trait method accepts
`Options: Option<Value>`). Workspace save targeting exists
(`workspace.save(uri)`/`saveAs(uri)` target `ITextFileService` exposed as
`TextFileService`/`textFileService` and `InstallEditorAndOutput` resolves the
payload URI), extension tab/group close exists (`MainThreadEditors` emits
`sky://editor/tab-close` / `sky://editor/tab-group-close`;
`InstallEditorOperations` closes through the exposed `EditorGroups`), per-tab
`AnyInputDto` descriptors map to `TabInputKind` by `EditorFlow`,
`WorkspaceSymbolProviderRegistry` exposure and quick-open registration exist,
comments snapshot replay works (`sky:comments:snapshot` ->
`CommentsProvider::CommentsSnapshot`), notebook editor-properties/document
change forwarding works, `{ light, dark }` tree icon preservation works
(`iconDark`), search pagination follows a deterministic sort, per-entry
keybinding recovery works, sync `updatedAt`/`data` envelope validation works,
DAP observer routing goes through `ObserveDapMessage`, localization `{0}`/`{1}`
placeholder substitution works, non-path dialog refusal works, and Air Ed25519
update verification fails closed. Main-window focus/active state is real:
`WindowStateDTO`/`WorkspaceState` track Tauri `WindowEvent::Focused` through
`SetWindowFocused`, `Binary/Main/AppLifecycle/Close.rs` sends
`ExtHostWindow$onDidChangeWindowFocus` / `ExtHostWindow$onDidChangeWindowActive`
(plus the existing native-handle notification), and `$getInitialState`
(`Protocol/MainContext` -> `WindowUI.rs`) reads the same recorded state. The
editor-inset callbacks (`ExtHostEditorInsets$*`/`editorInsets.*`), the bare
`$acceptEditorTabModel`/`$acceptTabGroupUpdate`/`$acceptTabOperation` aliases
and the extension test-runner requests
(`$extensionTestsExecute`/`$test_latency`/`$test_up`/`$test_down`) are mapped;
the reverse tables hold 347 notifications and 341 requests (684 distinct keys).
The committed Phase 1a derived parity manifest
`Cocoon/Source/Protocol/Generated/ReverseRoutes.ts` (688 rows, 684 distinct
keys) is rendered by `Maintain Codegen Reverse` from the policy's authored
tables plus Rest proxies/schemas and a sender scan; `Generated/ReversePolicy.ts`
holds the generated `RouteFacts` output alongside `RouteKeyGroups` (407),
`RouteBindings` (207) and `RouteKindOverrides` (49); `ReverseRoutes.test.ts`
checks parity with the live tables and `ReverseAudit.test.ts` reads the shared
policy. The Sky notebook kernel/execution bridge and workbench cell-edit
forwarding exist (with kind-1 `ModelChange` cell-output buffer revival in
Cocoon), alongside commenting-range caching with notebook-cell handling,
end-to-end dialog options, init-data `ResolveLanguage`/`ResolveUriScheme`,
terminal default-profile init, `asExternalUri` tunnel/`UriComponents` replies,
SCM unknown-handle refusals, Linux `notify-send` toasts, Maintain updater
minisign key-id/thumbprint/API-key notarization, Cocoon Relay reset on port
close, and Rest `vsda` omission; the reverse tables hold 347 notifications / 341
requests (684 keys). `Mountain` dispatches both IPC bridges in
`Configuration/Source/IPC/WindServiceHandlers/DispatchMatch.rs`.

**`Vine/Proto/Vine.proto`**

```proto
// Mountain -> Cocoon (CocoonService)
rpc ProcessMountainRequest(GenericRequest) returns (GenericResponse);
rpc SendMountainNotification(GenericNotification) returns (Empty);
rpc CancelOperation(CancelOperationRequest) returns (Empty);
rpc OpenChannelFromMountain(stream Envelope) returns (stream Envelope);

// Cocoon -> Mountain (MountainService)
rpc ProcessCocoonRequest(GenericRequest) returns (GenericResponse);
rpc SendCocoonNotification(GenericNotification) returns (Empty);
rpc CancelOperation(CancelOperationRequest) returns (Empty);
rpc OpenChannelFromCocoon(stream Envelope) returns (stream Envelope);
```

> [!NOTE]
>
> `Mountain`'s `GenericRequest` dispatcher routes explicit method names first
> and falls back to `Track` (`Passthrough`) for methods claimed by
> `EffectClaims`; unclaimed methods answer `-32601` ("Method '<method>' not
> found"). Handler atoms read parameters through `GenericRequest/Parameters.rs`,
> which accepts both the object shape and the MainThread positional-array shape
> (`Cocoon`'s `RelayParameters` normalizes the common methods to objects).
>
> `Track` has 29 domains (`MainThread` at index 28, `SCM` at 19,
> `Authentication` at 27). The generated `EffectClaims` table has 659 rows (645
> `Exact` + 14 `Prefix`/`Suffix`/`Gate`), `MainThread` owns 388 claims, and all
> 565 `MainThread` methods are covered by 39 explicit `GenericRequest` routes
> plus 526 `Track`-claimed methods. `LanguageFeatures::REGISTRATION` has 37 rows
> and `MAIN_REGISTRATION` 35 rows; `FeatureSurface` maps 32 provider variants,
> and `Environment/LanguageFeatureProvider` gained 7 provider dispatch paths and
> 9 modules.
>
> Surface dispatch precedence is manual tile -> `RPC::Family` -> Override ->
> generated `Native` replay -> `Relay` `Passthrough` fallback. The authored
> `Water/Override/Water/Overrides.rs` table has 195 rows (108 `Discard` / 46
> `Native` / 41 `Relay`), mirrored in
> `Mountain/Configuration/Override/Water/Surfaces.rs`. `Tile.rs` has 51 manual
> tiles, including `commands/getCommands`, `window/showWarningMessage`,
> `window/showErrorMessage`, `workspace/applyEdit` and `workspace/saveAll`. The
> generated `Surfaces.rs` has 402 rows (28 `Native` / 374 `Passthrough`); all
> 195 generated `VSCodeAPI` `Passthrough` rows are covered by the override table
> (108 `Discard` / 46 `Native` / 41 `Relay`). The effective `VSCodeAPI` table is
> 223 rows: 74 `Native` (28 generated + 46 override) / 41 `Relay` / 108
> `Discard` / 0 `Passthrough`; the override partition is 46 `Native` / 41
> `Relay` over 51 manual tiles.
>
> **Fidelity:** Water is the accurate generation pipeline (probes -> Tiles ->
> exported representations); the manual method currently used - reading VS Code
> source and porting it by hand while implementing Land - is the faithful one.

---

## Tier-Gated Implementation ⚙️

**Land** uses a configuration-driven selection mechanism for capabilities that
have multiple implementation strategies. Each capability is assigned a tier
value in `.env.Land`:

| Capability            | Tier Values                                                          | Purpose                                                |
| --------------------- | -------------------------------------------------------------------- | ------------------------------------------------------ |
| `FileSystem`          | `Layer2` (gRPC), `Layer3` (native in-language), `Layer4` (pure Rust) | File system access strategy                            |
| `RemoteProcedureCall` | `gRPC`, `SharedMemory`                                               | IPC transport mechanism                                |
| `FileWatcher`         | `Layer4`, `Layer5` (OS-level integration)                            | File system change notification                        |
| `Glob`                | JavaScript, Native (`globset` Rust)                                  | Glob pattern compilation                               |
| `Telemetry`           | `OTLP`, `Disabled`                                                   | Telemetry backend selection (`PostHog` decommissioned) |
| `HTTPProxy`           | `Hyper`, `Standard`                                                  | HTTP client implementation                             |

The tier selection propagates through every Element's build system
simultaneously. See
[Tier-Gated Implementation Selection](https://github.com/CodeEditorLand/Land/tree/Current/Documentation/GitHub/Workflow/TierGatedImplementationSelection.md)
for the full propagation workflow.

**`.env.Land`**

```sh
TierFileSystem=Layer2
TierGlob=JavaScript
TierFileWatcher=Layer4
```

> [!NOTE]
>
> These are the values the repository ships with; each one selects a different
> concrete implementation at build time.

---

## Data Flow Patterns 📊

### Read Request (File Open) 📊

```mermaid
sequenceDiagram
    participant User as User
    participant Sky as Sky UI
    participant Wind as Wind IFileService
    participant Mountain as Mountain (Rust)
    participant Disk as OS File System

    User->>Sky: Click file in Explorer
    Sky->>Wind: IEditorService.createEditorTab(uri)
    Wind->>Wind: ITextModelService.resolveModel(uri)
    Wind->>Mountain: Tauri invoke('read_file', { path })
    Mountain->>Disk: tokio::fs::read(path)
    Disk-->>Mountain: Uint8Array content
    Mountain-->>Wind: Return content buffer
    Wind->>Wind: Create ITextModel with content
    Wind-->>Sky: Editor tab with model
    Sky-->>User: File rendered in editor
```

### Extension Feature Request (Hover) 📊

```mermaid
sequenceDiagram
    participant User as User
    participant Sky as Sky UI
    participant Wind as Wind Editor
    participant Mountain as Mountain
    participant Cocoon as Cocoon Extension Host

    User->>Sky: Hover over symbol in editor
    Sky->>Wind: IEditorService.hover(position)
    Wind->>Mountain: Tauri invoke('hover', { uri, line, col })
    Mountain->>Cocoon: gRPC ProvideHover({ uri, line, col })
    Cocoon->>Cocoon: extHostLanguages provides HoverProvider
    Cocoon-->>Mountain: gRPC response (markdown content)
    Mountain-->>Wind: Hover result
    Wind-->>Sky: Render hover widget
    Sky-->>User: Hover tooltip displayed
```

### Configuration Change ⚙️

```mermaid
sequenceDiagram
    participant User as User
    participant Sky as Sky Settings UI
    participant Wind as Wind Configuration
    participant Mountain as Mountain
    participant Cocoon as Cocoon Extension Host

    User->>Sky: Change setting in settings editor
    Sky->>Wind: IConfigurationService.update(key, value)
    Wind->>Mountain: Tauri invoke('updateConfiguration', { key, value })
    Mountain->>Mountain: Update AppState, persist to settings.json
    Mountain-->>Wind: Tauri event 'configurationChanged'
    Mountain-->>Cocoon: gRPC notification (config changed)
    Wind->>Wind: Update local configuration cache
    Cocoon->>Cocoon: Update extension host configuration
    Wind-->>Sky: UI reflects new settings
    Sky-->>User: Setting applied
```

---

## Shim Interception Layer 🔵

Land includes a two-tier VS Code engine interception system for deep event
routing and performance tracing.

### Tiers ⚙️

| Tier               | Color | What                                        |
| ------------------ | ----- | ------------------------------------------- |
| `TierShim=None`    | -     | Disabled (default, zero overhead)           |
| `TierShim=Proxy`   | 🔵    | Audit-only: observe service resolution      |
| `TierShim=Replace` | 🔵    | Replace individual services with Land shims |
| `TierShim=Own`     | 🟠    | Engine-level prototype hooks active         |
| `TierShim=Preempt` | 🟠    | Full container ownership                    |

**`.env.Land`**

```sh
TierShim=None
```

> [!NOTE]
>
> At the default tier the shim code is compiled out entirely, so it costs
> nothing at runtime.

### Architecture 🏗️

Each layer names the file that installs it. The paths below are the real
locations in each Element's repository.

> [!NOTE] The `Output/...` paths and the service counts in this table are
> historical; there is no `Output` Element. The tracked shim is
> `Element/Wind/Source/Shim/` (`SwallowMap`, `RedirectBus`, `IPCInterceptor`,
> `EventInterceptor`, `NetworkProxy`, `AsyncProxy`, `QuickInputRedirect`,
> `ServiceRedirects`), gated by `TierShim` (default `None`).

| Layer              | Tier | Scope                     | Location                                                                                                                                                                                |
| ------------------ | ---- | ------------------------- | --------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- |
| L1 Error Handler   | 🟠   | All errors                | [Output/Source/Service/CEL/Land/Shim/Intercept/ErrorHandlerProxy.ts](https://github.com/CodeEditorLand/Output/tree/Current/Source/Service/CEL/Land/Shim/Intercept/ErrorHandlerProxy.ts) |
| L2 Event Emitter   | 🟠   | All events (474 services) | [Output/Source/Service/CEL/Land/Shim/Intercept/EmitterFireProxy.ts](https://github.com/CodeEditorLand/Output/tree/Current/Source/Service/CEL/Land/Shim/Intercept/EmitterFireProxy.ts)   |
| L3 Cancellation    | 🟠   | All aborts                | [Output/Source/Service/CEL/Land/Shim/Intercept/CancellationProxy.ts](https://github.com/CodeEditorLand/Output/tree/Current/Source/Service/CEL/Land/Shim/Intercept/CancellationProxy.ts) |
| L4 Disposable      | 🟠   | All resources             | [Output/Source/Service/CEL/Land/Shim/Intercept/DisposableProxy.ts](https://github.com/CodeEditorLand/Output/tree/Current/Source/Service/CEL/Land/Shim/Intercept/DisposableProxy.ts)     |
| L5 Async Scheduler | 🟠   | All async scheduling      | [Wind/Source/Shim/AsyncProxy.ts](https://github.com/CodeEditorLand/Wind/tree/Current/Source/Shim/AsyncProxy.ts)                                                                         |
| L8 Timing          | 🟠   | Microsecond tracing       | [Output/Source/Service/CEL/Land/Shim/Intercept/TimingProxy.ts](https://github.com/CodeEditorLand/Output/tree/Current/Source/Service/CEL/Land/Shim/Intercept/TimingProxy.ts)             |
| IPC Routing        | 🔵   | 15/22 domains             | [Wind/Source/Shim/SwallowMap.ts](https://github.com/CodeEditorLand/Wind/tree/Current/Source/Shim/SwallowMap.ts)                                                                         |
| DI Container       | 🔵   | 35 services               | [Output/Source/Service/CEL/Land/Shim/Init.ts](https://github.com/CodeEditorLand/Output/tree/Current/Source/Service/CEL/Land/Shim/Init.ts)                                               |
| Node.js Modules    | 🔵   | fs/child_process          | [Cocoon/Source/Shim/NodeModuleInterceptor.ts](https://github.com/CodeEditorLand/Cocoon/tree/Current/Source/Shim/NodeModuleInterceptor.ts)                                               |
| Network            | 🔵   | fetch/XHR                 | [Wind/Source/Shim/NetworkProxy.ts](https://github.com/CodeEditorLand/Wind/tree/Current/Source/Shim/NetworkProxy.ts)                                                                     |
| DOM Events         | 🔵   | EventTarget               | [Wind/Source/Shim/EventInterceptor.ts](https://github.com/CodeEditorLand/Wind/tree/Current/Source/Shim/EventInterceptor.ts)                                                             |

> [!IMPORTANT]
>
> Earlier revisions of this document listed these files as `Output/Shim/...`,
> `Wind/Shim/...` and `Cocoon/Shim/...`; the real trees place them under each
> Element's `Source/` directory.

### Rust Side 🦀

Mountain's
[Source/Shim/SwallowMap.rs](https://github.com/CodeEditorLand/Mountain/tree/Current/Source/Shim/SwallowMap.rs)
provides IPC-level pattern matching.
[DispatchMatch.rs](https://github.com/CodeEditorLand/Mountain/tree/Current/Source/IPC/WindServiceHandlers/DispatchMatch.rs)
checks the SwallowMap before routing commands.
[CreateEffectForRequest/Shim/Matches.rs](https://github.com/CodeEditorLand/Mountain/tree/Current/Source/Track/Effect/CreateEffectForRequest/Shim/Matches.rs)
gets first priority in the gRPC domain chain.

**`Mountain/Source/Track/Effect/CreateEffectForRequest/Shim/Matches.rs`**

```rust
pub fn Fn(_method:&str) -> bool { Gate::Enabled::Fn() }
```

> [!NOTE]
>
> Returning the gate state unconditionally is what places this module ahead of
> every other domain in the chain.

**`Mountain/Source/Shim/SwallowMap.rs`**

```rust
pub enum SwallowAction {
	Swallow,
	Passthrough,
	Mixed,
	Discard,
}
```

> [!NOTE]
>
> Rules are checked in insertion order and the first match wins.

---

## Related Documentation 📋

- [BuildPipeline](https://github.com/CodeEditorLand/Land/tree/Current/Documentation/GitHub/BuildPipeline.md) -
  Full build pipeline from env files to binary artifacts
- [EditorCore](https://github.com/CodeEditorLand/Land/tree/Current/Documentation/GitHub/EditorCore.md) -
  Editor workbench adaptation and `Wind` service layer
- [Polyfills](https://github.com/CodeEditorLand/Land/tree/Current/Documentation/GitHub/Polyfills.md) -
  Compatibility shims and initialization layers
- [RustInfrastructure](https://github.com/CodeEditorLand/Land/tree/Current/Documentation/GitHub/RustInfrastructure.md) -
  `Rust` backend component internals
- [InterComponentProtocol](https://github.com/CodeEditorLand/Land/tree/Current/Documentation/GitHub/InterComponentProtocol.md) -
  `gRPC` protocol specification
- [Building](https://github.com/CodeEditorLand/Land/tree/Current/Documentation/GitHub/Building.md) -
  Build instructions and prerequisites
- [BuildMatrix](https://github.com/CodeEditorLand/Land/tree/Current/Documentation/GitHub/BuildMatrix.md) -
  Build variant profile reference
- [EnvironmentVariables](https://github.com/CodeEditorLand/Land/tree/Current/Documentation/GitHub/EnvironmentVariables.md) -
  Complete env var reference
- [Workflow/](https://github.com/CodeEditorLand/Land/tree/Current/Documentation/GitHub/Workflow) -
  Detailed component interaction workflows
- [VSCode-API-Coverage-Matrix](https://github.com/CodeEditorLand/Land/tree/Current/Documentation/GitHub/VSCode-API-Coverage-Matrix.md) -
  `vscode.*` API implementation status per namespace

### Sibling Paths Within This Directory 📖

Every document above is linked by its canonical `tree/Current` URL. All of them
are also siblings of this file inside
[Documentation/GitHub/](https://github.com/CodeEditorLand/Land/tree/Current/Documentation/GitHub),
so the same targets resolve locally when the repository is checked out:

| Document                   | Local sibling path                                                                           |
| -------------------------- | -------------------------------------------------------------------------------------------- |
| BuildPipeline              | [BuildPipeline.md](BuildPipeline.md)                                                         |
| EditorCore                 | [EditorCore.md](EditorCore.md)                                                               |
| Polyfills                  | [Polyfills.md](Polyfills.md)                                                                 |
| RustInfrastructure         | [RustInfrastructure.md](RustInfrastructure.md)                                               |
| InterComponentProtocol     | [InterComponentProtocol.md](InterComponentProtocol.md)                                       |
| Building                   | [Building.md](Building.md)                                                                   |
| BuildMatrix                | [BuildMatrix.md](BuildMatrix.md)                                                             |
| EnvironmentVariables       | [EnvironmentVariables.md](EnvironmentVariables.md)                                           |
| Workflow index             | [Workflow/](Workflow/)                                                                       |
| Tier-Gated Selection       | [Workflow/TierGatedImplementationSelection.md](Workflow/TierGatedImplementationSelection.md) |
| VSCode-API-Coverage-Matrix | [VSCode-API-Coverage-Matrix.md](VSCode-API-Coverage-Matrix.md)                               |

---

**Project Maintainers:** Source Open
([Source/Open@Editor.Land](mailto:Source/Open@Editor.Land)) |
[GitHub Repository](https://github.com/CodeEditorLand/Land) |
[Report an Issue](https://github.com/CodeEditorLand/Land/issues)
