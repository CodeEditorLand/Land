# Land System Architecture

The complete system architecture of the [**Land**][Land] 🏞️ code editor. It
covers the process model, inter-component communication patterns, component
responsibilities, and the layered design that enables multi-process operation on
`macOS`, `Windows`, and `Linux`.

Each section states its own context and can be read on its own. Mappings are
given as tables, flows as diagrams, and every subsystem carries a short snippet
drawn from the real source tree.

---

## Table of Contents 📑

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

[**Land**][Land] 🏞️ operates as a multi-process application with three
concurrent processes:

| Process        | Element                             | Language                 | Purpose                                                                                                           |
| -------------- | ----------------------------------- | ------------------------ | ----------------------------------------------------------------------------------------------------------------- |
| Native Backend | [`Mountain`][Mountain] ⛰️           | `Rust` (`Tauri`)         | Application lifecycle, OS operations, `gRPC` server, process supervision ([`Air`][Air] 🪁, [`Cocoon`][Cocoon] 🦋) |
| Extension Host | [`Cocoon`][Cocoon] 🦋               | `TypeScript` (`Node.js`) | Vanilla VS Code extension host (in-process), `MainContext` `Relay` to [`Mountain`][Mountain] ⛰️                   |
| UI Renderer    | [`Wind`][Wind] 🍃 + [`Sky`][Sky] 🌌 | `TypeScript` (WebView)   | Editor UI rendering, `Electron`→`Tauri` compatibility layer, workbench services, `Astro` page composition         |

A fourth optional process, the background daemon ([`Air`][Air] 🪁), runs as a
persistent sidecar for updates and indexing.

### Routing Between Processes 🌐

The `TierIPC` environment variable controls whether [`Wind`][Wind] 🍃 routes IPC
through [`Mountain`][Mountain] ⛰️ (default), fall back to [`Cocoon`][Cocoon] 🦋
on miss (`NodeDeferred`), or bypass [`Mountain`][Mountain] ⛰️ entirely (`Node`).

Per-subsystem overrides (`TierTerminal`, `TierSCM`, `TierAuth`, etc.) allow
independent routing per channel. See
[EnvironmentVariables.md][EnvironmentVariablesDoc].

**`.env.Land`**

```sh
TierIPC=Mountain
```

> [!NOTE]
>
> **TierIPC note:** [`Wind`][Wind] 🍃 resolves its route record from the
> environment when it loads, so this default can be changed without a rebuild.

### Process Topology 🗺️

```mermaid
graph TB
    subgraph Mountain["Mountain (Native Backend - Rust/Tauri)"]
        AppState["AppState<br/>(Configuration, Extensions, Workspace)"]
        gRPC["gRPC Server<br/>(Vine protocol, port 50051)"]
        ProcMgr["Process Manager<br/>(Cocoon, Air sidecar launch)"]
        TauriCmd["Tauri Commands<br/>(IPC handler registration)"]
        TauriEvt["Tauri Events<br/>(push to WebView)"]
        FileSys["File System<br/>(native tokio implementation)"]
    end

    subgraph Cocoon["Cocoon (Extension Host - Node.js sidecar)"]
        ExtHost["Vanilla extensionHostProcess.js<br/>(in-process)"]
    end

    subgraph WindSky["Wind + Sky (UI WebView - Astro + Tauri)"]
        Wind[Wind Compatibility Layer<br/>Preload, IPC routes, shim]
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

[**Land**][Land] 🏞️ comprises 17 Elements: [`Air`][Air] 🪁, [`Cache`][Cache] 📦,
[`Cocoon`][Cocoon] 🦋, [`Common`][Common] 🧑🏻‍🏭, [`Echo`][Echo] 📣,
[`Exchange`][Exchange] 🔁, [`Grove`][Grove] 🌳, [`Maintain`][Maintain] 💪🏻,
[`Mist`][Mist] 🌫️, [`Mountain`][Mountain] ⛰️, [`Rest`][Rest] ⛱️,
[`SideCar`][SideCar] 🚃, [`Sky`][Sky] 🌌, [`Vine`][Vine] 🌿,
[`Water`][Water] 💧, [`Wind`][Wind] 🍃 and [`Worker`][Worker] 🍩. They are
vendored under [Element/][ElementIndexDoc] as a submodule, and each Element also
has its own repository under the `CodeEditorLand` organisation.

### Rust Components (Native) 🦀

| Component                   | Crate Type           | Role                                                                                                                                                                                                                                                                                                                                                                                                                            |
| --------------------------- | -------------------- | ------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- |
| [**Common**][Common] 🧑🏻‍🏭     | Library              | Shared contract layer: async trait contracts, DTOs, error types and the `EffectSmol` async-result helpers. Service interfaces (`FileSystem::Reader`, `Configuration::Provider`, etc.) are declared here; concrete hosts implement them.                                                                                                                                                                                         |
| [**Echo**][Echo] 📣         | Library              | Bounded work-stealing task scheduler. Implements priority-based scheduling (`High`/`Normal`/`Low`) with lock-free deques (`crossbeam-deque`). Core execution engine for [`Mountain`][Mountain] ⛰️'s async workloads.                                                                                                                                                                                                            |
| [**Mountain**][Mountain] ⛰️ | Binary (`Tauri`)     | Primary native application. Implements every trait from [`Common`][Common] 🧑🏻‍🏭. Hosts the `gRPC` server ([`Vine`][Vine] 🌿 protocol), manages `AppState`, dispatches `Tauri` commands, orchestrates sidecar lifecycle, owns OS-level capabilities (file system, terminal PTY, clipboard, dialogs).                                                                                                                               |
| [**Mist**][Mist] 🌫️         | Library              | Library-only loopback DNS for the explicit `editor.land` zone. `DNS` and `WebSocket` features are off by default; `MistDNS=Enabled` gates the runtime server. Serves SOA/NS/A records (TTL 300); in-zone names without a record get `NXDOMAIN`, out-of-zone names get `REFUSED`, AXFR is denied, and there is no DNSSEC or forwarding. Used optionally by [`Mountain`][Mountain] ⛰️ and [`Air`][Air] 🪁.                        |
| [**Air**][Air] 🪁           | Binary               | Background daemon spawned by [`Mountain`][Mountain] ⛰️'s `AirStart` when `AirIntegration` is enabled. Handles: update downloads and verification, file indexing and search, cryptographic signing and authentication, background asset downloading, health monitoring, metrics collection. Communicates via `gRPC` on port `50053`.                                                                                             |
| [**Rest**][Rest] ⛱️         | Binary + Library     | High-performance `TypeScript` compiler built on `OXC` (Oxidation Compiler). Handles decorators, class field transformations, `JSX`. Owns the compiled VS Code tree (`extensionHostProcess.js`, workbench bundle) that [`Cocoon`][Cocoon] 🦋 and [`Sky`][Sky] 🌌 consume.                                                                                                                                                        |
| [**Exchange**][Exchange] 🔁 | Binary + Library     | Element-agnostic export plane. Scans each Element's Composite assembly (`Element/<Name>/Configuration/Source/Assembly.rs`, or `Element/<Name>/Configuration/Source/Runtime/Assembly.rs`) as source, projects `Composite::Vocabulary::Export::Export::ExportExport` records, resolves `Requires`/`Provides` and publishes the `Store::Interface::Export` family; never imports another Element's crate.                          |
| [**Grove**][Grove] 🌳       | Library + Binary     | Native `Rust`/`WASM` extension host. Provides a sandboxed environment via `Wasmtime` for running `WASM`-compiled VS Code extensions. Shares the same VS Code API surface as [`Cocoon`][Cocoon] 🦋. Supports `gRPC`, IPC, and `WASM` host function transport strategies.                                                                                                                                                         |
| [**SideCar**][SideCar] 🚃   | Library + 3 Binaries | Vendored runtime binary management with three binaries (`Download`, [`SideCar`][SideCar], `SideCarServe`). Packages exact `Node.js` binaries per target triple (`aarch64`/`x86_64` for `macOS`/`Linux`/`Windows`), providing download, caching, version resolution, and `Git LFS` management. Consumed at [`Mountain`][Mountain] ⛰️ build time; does not depend on [`Mist`][Mist] 🌫️.                                           |
| [**Maintain**][Maintain] 💪🏻 | Binary + Library     | `Rust` CLI for build, update, format, codegen and repository maintenance. Builds select one shell variant through `Maintain Build --Variant <name>` or one profile through `Maintain Build --Profile <name>`; each Element keeps its own build/smoke scripts (`prepublishOnly.sh`, and `Run.sh` where present).                                                                                                                 |
| [**Cache**][Cache] 📦       | Library              | Process-wide caching primitives (`AssetMemoryMap`, `PathCanon`).                                                                                                                                                                                                                                                                                                                                                                |
| [**Vine**][Vine] 🌿         | Protocol Library     | gRPC protocol definitions for all inter-process communication. Defines `Element/Vine/Proto/Vine.proto` - the service contracts used between [`Mountain`][Mountain] ⛰️ (port 50051) and [`Cocoon`][Cocoon] 🦋 (port 50052), and between [`Mountain`][Mountain] and [`Air`][Air] 🪁 (port 50053). Loopback by default with a per-session token and optional TLS. Compiled stubs are consumed by every Element that speaks `gRPC`. |

#### [`Common`][Common] 🧑🏻‍🏭: the trait foundation

**`Element/Common/Configuration/Source/Workbench/FileSystem/Contract/Reader.rs`**

```rust
#[async_trait]
pub trait Trait: Environment::RuntimeEnvironment + Send + Sync {
	async fn ReadFile(&self, Path:&PathBuf) -> Result<Vec<u8>, Common::ErrorCommon>;
}
```

> [!NOTE]
>
> [`Common`][Common] 🧑🏻‍🏭 declares the contract only; [`Mountain`][Mountain] ⛰️
> supplies the `tokio`-backed implementation.

#### [`Echo`][Echo] 📣: priority scheduling

**`Element/Echo/Configuration/Source/Task/Priority.rs`**

```rust
pub enum Enum {
	High,
	Normal,
	Low,
}
```

> [!NOTE]
>
> Scheduler order follows this enum, so `High` work never queues behind
> indexing.

#### [`Vine`][Vine] 🌿: the wire contract

**`Element/Vine/Proto/Vine.proto`**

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
> `Watch`). `MainContext` methods travel through
> `Vine.CocoonService/ProcessMountainRequest` and the `OpenChannelFromMountain`
> stream. The typed handler modules under
> `Element/Mountain/Configuration/Source/RPC/Cocoon/CocoonService/Handler/` are
> reference-only; the only typed handlers with a live caller are
> `Initialization::CancelOperation` (the `cancel_operation` RPC) and
> `Terminal::ResizeTerminal` (the `terminal.resize` notification).

### TypeScript Components (Web / Node.js) 📜

| Component               | Framework                                                         | Role                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                |
| ----------------------- | ----------------------------------------------------------------- | ----------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- |
| [**Cocoon**][Cocoon] 🦋 | `Node.js` + [`Rest`][Rest] ⛱️ (`Compile` OXC / `Bundle` Rolldown) | `Node.js` extension host sidecar. The default single-process path hosts the vanilla VS Code `extensionHostProcess.js` from [`Rest`][Rest] in-process; the `Child`, [`Worker`][Worker] 🍩 and `Stdio` hosting variants remain available. `MainContext` methods are `Relay`ed to [`Mountain`][Mountain] ⛰️'s `Vine.CocoonService/ProcessMountainRequest` (565 methods, 0 `Upstream`; six authored `Native` bootstrap replies); [`Mountain`][Mountain] `-32601`/`Unimplemented` becomes `Passthrough` (`undefined`). `Element/Cocoon/Source/Protocol/Reverse.ts` dispatches Mountain/Sky reverse calls into the ext-host proxies. `InitData` is read from `LAND_INIT_DATA_FILE` when [`Mountain`][Mountain] supplies it. Extension dependencies are activated in topological order with a cycle guard.                                                                                                                                     |
| [**Wind**][Wind] 🍃     | `TypeScript` + `Rest Compile`                                     | Renderer-side `Electron` → `Tauri` compatibility layer: installs `window.vscode` (`Element/Wind/Source/Preload.ts`), implements `IMainProcessService`/`IChannel` over `MountainIPCInvoke` (`Element/Wind/Source/Service/TauriMainProcessService.ts`), routes channel prefixes by tier ([`Mountain`][Mountain] ⛰️, `Node`/`NodeDeferred` via `cocoon:request`, `WebSocket`), and owns the route manifest in `Element/Wind/Source/Configuration/{Route,RouteCatalog}.ts`, consumed by [`Sky`][Sky] 🌌 via `@codeeditorland/wind`. The optional shim layer (`TierShim`) defaults to `None`.                                                                                                                                                                                                                                                                                                                                            |
| [**Sky**][Sky] 🌌       | `Astro` + `Vite`                                                  | UI component layer. Renders the editor interface (editor, sidebar, activity bar, status bar, panels) using `Astro` pages. Loads the VS Code workbench from `@codeeditorland/rest` and bridges `Tauri` events through `SkyBridge` (per-domain installers in `Element/Sky/Source/Function/Sky/Bridge/`). Ten shells share one `Element/Sky/Source/Function/CSP.ts`; `SkyBridge` carries 182 `sky://` channels in the generated `Element/Sky/Source/Function/Generated/SkyChannels.ts` (excluded from CI for now).                                                                                                                                                                                                                                                                                                                                                                                                                     |
| [**Rest**][Rest] ⛱️     | `Rust` (`OXC`)                                                    | Owns the compiled VS Code tree (`@codeeditorland/rest`): compiles the pinned VS Code source, places provider modules (`Substitute::Install` for telemetry, update and gallery, 4 realised contracts across 3 providers), rewrites upstream URLs and polyfill seams (`FileProtocol` -> `extensions:get`/`file:read`, `IPCRenderer` Tauri listeners/event mapping, `Process` nativeHost commands, `Search` cache clear, host-aware `Webview` `BlobScript`/CSP, `CELExposeAccessor` with `OutputChannelRegistry`/`Decorations` aliases, `ModuleBootstrap` MessagePort pair), and derives fact/model data. The compiler's `Build::Fn` does real compilation with `Walk` fixes, `Mangle`/`StripComments`/`Minify` flags and extension user roots; `Substitute::Install` runs in the live watch pipeline and `Server Rewritten` includes `ExtHostShim.Written`. Consumed by [`Cocoon`][Cocoon] 🦋, [`Sky`][Sky] 🌌 and [`Wind`][Wind] 🍃. |
| [**Worker**][Worker] 🍩 | `Rest Compile`                                                    | Service worker implementation. Provides asset caching (network-first for navigation, cache-first for static assets), offline support, and dynamic CSS loading. Intercepts JS imports of CSS files and responds with JS modules that trigger `<link>` tag injection.                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                 |

#### [`Sky`][Sky] 🌌: the bridge surface

**`Element/Sky/Source/Function/Sky/Bridge.ts`**

```ts
// Element/Sky/Source/Function/Sky/Bridge.ts        56 lines
// Element/Sky/Source/Function/Sky/Bridge/*.ts      38 files
```

> [!NOTE]
>
> The bridge entry point delegates to per-domain installers such as
> `Element/Sky/Source/Function/Sky/Bridge/InstallSearch.ts` and
> `Element/Sky/Source/Function/Sky/Bridge/InstallWebView.ts` rather than holding
> all wiring in one file.

---

## IPC Architecture 🔌

### Inter-Process Communication Matrix 🌐

| Source                            | Sink                              | Protocol                        | Transport        | Port    |
| --------------------------------- | --------------------------------- | ------------------------------- | ---------------- | ------- |
| [`Mountain`][Mountain] ⛰️         | [`Cocoon`][Cocoon] 🦋             | `gRPC` (`Vine.proto`)           | TCP (localhost)  | `50052` |
| [`Cocoon`][Cocoon] 🦋             | [`Mountain`][Mountain] ⛰️         | `gRPC` (`Vine.proto`)           | TCP (localhost)  | `50051` |
| [`Mountain`][Mountain] ⛰️         | [`Air`][Air] 🪁                   | `gRPC`                          | TCP (localhost)  | `50053` |
| [`Wind`][Wind] 🍃/[`Sky`][Sky] 🌌 | [`Mountain`][Mountain] ⛰️         | `Tauri` Commands                | IPC (in-process) | N/A     |
| [`Mountain`][Mountain] ⛰️         | [`Wind`][Wind] 🍃/[`Sky`][Sky] 🌌 | `Tauri` Events                  | IPC (in-process) | N/A     |
| [`Cocoon`][Cocoon] 🦋 extensions  | [`Mountain`][Mountain] ⛰️         | `gRPC` (via [`Cocoon`][Cocoon]) | TCP (localhost)  | `50051` |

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
    participant Wind as Wind (Electron→Tauri Compatibility)
    participant Mountain as Mountain (Rust Backend)
    participant Cocoon as Cocoon (Extension Host)

    User->>Sky: User action (click, keypress)
    Sky->>Wind: Invoke Wind service
    Wind->>Wind: Route, tier and channel resolution
    Wind->>Mountain: Tauri invoke() command

    alt Requires extension
        Mountain->>Cocoon: gRPC request (Vine.CocoonService/ProcessMountainRequest)
        Cocoon->>Cocoon: Extension processes via vanilla extension host
        Cocoon-->>Mountain: gRPC response
    end

    Mountain-->>Wind: Tauri command response / event
    Wind-->>Sky: State update
    Sky-->>User: UI renders change
```

### Protocol Layers 🌐

[**Land**][Land] 🏞️'s IPC uses three distinct protocol layers:

1. **`Tauri` Commands (request-response):** [`Wind`][Wind] 🍃 invokes
   [`Mountain`][Mountain] ⛰️ handlers through `@tauri-apps/api` `invoke()`. Each
   command maps to a registered `Rust` handler in [`Mountain`][Mountain] ⛰️.
    - Used for: file read/write, configuration get/set, dialog open, terminal
      operations

2. **`Tauri` Events (push from [`Mountain`][Mountain] ⛰️):**
   [`Mountain`][Mountain] ⛰️ emits events that [`Wind`][Wind] 🍃 listens to.
    - Used for: configuration change notifications, extension activation
      signals, terminal output streaming

3. **`gRPC` (bidirectional streaming):** [`Mountain`][Mountain] ⛰️ and
   [`Cocoon`][Cocoon] 🦋 communicate via protocol buffers over `gRPC`. The
   service contracts are defined in `Element/Vine/Proto/Vine.proto`.
    - Used for: `MainContext` `Relay` calls
      (`Vine.CocoonService/ProcessMountainRequest`), reverse calls
      (`ProcessCocoonRequest`), command execution, language feature requests
      (hover, completion, definition), webview panel communication. All of these
      travel through the generic RPCs or the `Envelope` stream; renderer traffic
      uses `RendererService`'s five generic RPCs. The typed handler modules
      under
      `Element/Mountain/Configuration/Source/RPC/Cocoon/CocoonService/Handler/`
      are reference-only; only `Initialization::CancelOperation` and
      `Terminal::ResizeTerminal` have live callers.
    - Extension-host startup itself is a socket handshake (`Ready` →
      `Initialized` → `RPC`): [`Mountain`][Mountain] ⛰️ writes
      `CocoonInitData.json` and passes it as `LAND_INIT_DATA_FILE`; it is not an
      `Initialize` gRPC call.

**`Element/Wind/Source/IPC/Channel.ts`**

```ts
const { default: Channels } = await import("./Channel.js");
IPCService.invoke(Channels.ExtensionsInstall)([VsixPath]);
```

> [!NOTE]
>
> Wire strings live in one registry that mirrors the `Channel` enum in
> [Common][CommonWorkbenchIPCSource] 🧑🏻‍🏭.

### TierIPC Routing ⚙️

[`Wind`][Wind] 🍃 supports three routing modes, selected by the `TierIPC`
environment variable:

| Value                     | Behaviour                                                                                                                  |
| ------------------------- | -------------------------------------------------------------------------------------------------------------------------- |
| [`Mountain`][Mountain] ⛰️ | All IPC calls route to [`Mountain`][Mountain] Tauri backend (default)                                                      |
| `NodeDeferred`            | [`Mountain`][Mountain] ⛰️ first; falls back to [`Cocoon`][Cocoon] 🦋 `cocoon:request` bridge on miss or `undefined` return |
| `Node`                    | All calls route to [`Cocoon`][Cocoon] 🦋 Node.js process via `cocoon:request` bridge                                       |

Per-subsystem tier variables (`TierTerminal`, `TierSCM`, `TierDebug`,
`TierLanguageFeatures`, `TierAuth`, `TierTasks`, etc.) override `TierIPC` for
individual channel prefixes.

For example, `TierTasks=Node` is the default even when the global
`TierIPC=Mountain`, because those handlers live in [`Cocoon`][Cocoon] 🦋's
extension host. `TierAuth` defaults to `Mountain`: authentication is served
natively by Mountain's `Authentication::ContractAuthentication` (`auth:*`), and
Cocoon has no auth route.

This is a runtime switch - no rebuild required. Set in `.env.Land` as
`TierIPC=NodeDeferred` to keep [`Mountain`][Mountain] ⛰️ first while routing
missed channels to [`Cocoon`][Cocoon] 🦋.

**`.env.Land`**

```sh
TierTerminal=Mountain
TierTasks=Node
TierAuth=Mountain
```

> [!NOTE]
>
> `TierTasks` opts out of the [`Mountain`][Mountain] ⛰️ default in the shipped
> configuration; `TierAuth` defaults to [`Mountain`][Mountain] ⛰️ (native-only).

---

## Service Layer Design 🧩

### [`Common`][Common] 🧑🏻‍🏭 Trait Architecture (Rust side) 🧩

The [`Common`][Common] 🧑🏻‍🏭 crate defines application capabilities as async trait
contracts, grouped by namespace:

```text
Common::Contract
    +-- Configuration (Provider, Inspector, DTO, Target)
    +-- Command (Register, Execute)
    +-- ExtensionManagement
    +-- Authentication, Chat, Comments, CustomEditor, Debug, Decoration, Diagnostic, Document

Common::Workbench
    +-- FileSystem (Reader, Writer, Watcher, Provider, DTO)
    +-- IPC (Channel, Route), Keybinding, LanguageFeature, LanguageModel
    +-- Localization, Notebook, Output, Progress, Search, Secret

Common::Services
    +-- Project: Workspace, Storage, SourceControlManagement, Tasks, Synchronization
    +-- Surface (interface-facing service contracts): Terminal, Window, Webview, TreeView, StatusBar, URIHandler, UserInterface
    +-- Quality: Testing
```

`Common::Services::Surface` is the interface-facing service-contract module (not
the `Notice<SurfaceKind>` framework namespace). Every service row is a typed
`Container<Subject: Kind>`/`Notice<Subject: Kind>` row over the canonical
[Container / Carrier Algebra][ContainerCarrierAlgebraDoc] schema: the
domain-neutral `Substrate/Carrier` core is re-exported by `Common::Notice`
(`pub use Carrier::*;` plus Common domain subjects), with `Link<R>` edges,
`Facet`/`Facets`, `Channel`/route/delivery, `Placeholder` holes and Container
measurement types; the Canonical Type Ontology layer lives at
`Substrate/Carrier/Source/Ontology.rs` + `Source/Ontology/**` and is re-exported
through `Common::Notice`.

[`Mountain`][Mountain] ⛰️ implements every contract with concrete `Rust`
implementations. [`Cocoon`][Cocoon] 🦋 and [`Wind`][Wind] 🍃 do not implement
the Rust contracts; they reach [`Mountain`][Mountain] ⛰️'s implementations
through the `Relay` and Tauri IPC paths.

### [`Wind`][Wind] 🍃 Compatibility Layer (UI side) 🧩

[`Wind`][Wind] 🍃 supplies the `Electron`-shaped surface the VS Code workbench
expects and translates it into `Tauri` IPC, the renderer `gRPC` client, or the
[`Cocoon`][Cocoon] 🦋 bridge. Its modules group by responsibility:

| Module group         | Location                                                                                          | Role                                                                                                                                           |
| -------------------- | ------------------------------------------------------------------------------------------------- | ---------------------------------------------------------------------------------------------------------------------------------------------- |
| Preload              | `Element/Wind/Source/Preload.ts`                                                                  | Installs `window.vscode`, `ipcRenderer`, `context`, `process` and `webFrame`; dispatches `land-preload-ready`.                                 |
| Install              | `Element/Wind/Source/Function/Install/Function/Install.ts`                                        | Installs the preload globals for [`Sky`][Sky] 🌌 and selects the host invoke seam.                                                             |
| Main-process service | `Element/Wind/Source/Service/TauriMainProcessService.ts`                                          | Implements `IMainProcessService`/`IChannel` over `MountainIPCInvoke`, `Vine.RendererService` or `cocoon:request`.                              |
| Channel routing      | `Element/Wind/Source/IPC/ChannelRoute.ts`, `Element/Wind/Source/IPC/ChannelRouteMap.ts`           | Resolves a channel name to its [`Mountain`][Mountain] ⛰️ route prefix from the generated `Channel` and `ChannelRouteMap` mirrors.              |
| Route manifest       | `Element/Wind/Source/Configuration/Route.ts`, `Element/Wind/Source/Configuration/RouteCatalog.ts` | Resolves the single Route record and the R1-R43 catalog; [`Sky`][Sky] 🌌 consumes it through `@codeeditorland/wind`.                           |
| Shim                 | `Element/Wind/Source/Shim/`                                                                       | `TierShim`-gated `SwallowMap`, `RedirectBus`, `IPCInterceptor`, `EventInterceptor`, `AsyncProxy`, `QuickInputRedirect` and `ServiceRedirects`. |

```mermaid
graph LR
    Sky[Sky UI] --> Preload[Wind Preload.ts]
    Preload --> Service[TauriMainProcessService]
    Service --> Route[Configuration/Route.ts]
    Service --> ChannelRoute[IPC/ChannelRoute.ts]
    Service --> Mountain[MountainIPCInvoke]
    Service --> gRPC[Vine.RendererService]
    Service --> Cocoon[cocoon:request]
    Service -.-> Shim[TierShim interceptors]
    Mountain --> MountainBackend[Mountain]
    gRPC --> MountainBackend
```

The optional shim layer is selected by `TierShim` (default `None`); with `None`
the shim modules are dead-code-eliminated from the bundle.

### [`Cocoon`][Cocoon] 🦋 Bootstrap and Extension Architecture 🚀

[`Cocoon`][Cocoon] 🦋's composition root is
`Element/Cocoon/Source/Bootstrap/Implementation/Cocoon/Main.ts`. `RunParent()`
listens on a named pipe/socket, imports the vanilla `extensionHostProcess.js`
in-process, runs the `Ready`/`Initialized`/`RPC` handshake, registers
`MainContext` handlers and drives the workspace, configuration and extension
services. The same process that owns the IPC listener imports the extension host
on the default `CocoonInProcess` path; `LAND_EXTHOST_CHILD=1` selects the opt-in
`CocoonChild` variant, and the Worker and Stdio variants remain available.

The bootstrap order is:

1. **Socket listener** - bind the ext-host socket and start the
   [`Cocoon`][Cocoon] 🦋 [`Vine`][Vine] 🌿 gRPC server on
   `127.0.0.1:${COCOON_GRPC_PORT || 50052}` beside it.
2. **Extension host** - import `extensionHostProcess.js` from [`Rest`][Rest] ⛱️
   in-process and complete the `Ready`/`Initialized`/`RPC` handshake.
3. **InitData** - read `LAND_INIT_DATA_FILE` when [`Mountain`][Mountain] ⛰️
   supplies it; fall back to synthesizing init data otherwise.
4. **MainContext and Reverse** - register the `MainContext` handlers and create
   the `Element/Cocoon/Source/Protocol/Reverse.ts` dispatcher.
5. **[`Mountain`][Mountain] ⛰️ connection** - connect the [`Vine`][Vine] 🌿 client
   to [`Mountain`][Mountain] ⛰️ at port `50051` with the client's retry/backoff
   loop (30 s connect budget).
6. **Extensions** - activate enabled extensions; extension dependencies are
   activated in topological order with an `InProgress` set cycle guard to
   prevent circular-dependency deadlocks.

**`Element/Cocoon/Source/Bootstrap/Implementation/Cocoon/Main.ts`**

```ts
// Single-process host: the same process that owns the IPC listener imports
// the vanilla extension host, which connects back to `Pipe`.
process.env["LAND_VSCODE_OUT"] = Out;
if (Pipe) process.env["VSCODE_EXTHOST_IPC_HOOK"] = Pipe;
```

> [!NOTE]
>
> `HandleConnection` attaches the accepted ext-host connection as the
> [`Vine`][Vine] 🌿 `ExtHostSink` and installs the [`Mountain`][Mountain] ⛰️
> handlers once.

### Extension-Host Boundary: Relay and Reverse 🔀

The vanilla extension host from [`Rest`][Rest] ⛱️ runs in-process; every
`MainContext` method is classified by the Maintain-generated table as `Relay`
(565 methods, 0 `Upstream`; six authored `Native` bootstrap replies). A `Relay`
call is forwarded by `Element/Cocoon/Source/Protocol/Relay.ts` to
[`Mountain`][Mountain] ⛰️'s `Vine.CocoonService/ProcessMountainRequest` using
the shape-aware `RelayMethod` / `RelayParameters` normalization. A
[`Mountain`][Mountain] ⛰️ `-32601`/`Unimplemented`/`Method ... not found` reply is
recorded as `Passthrough` and resolves `undefined`; any other failure records
`Relay:Failed` and propagates.

Calls in the other direction (Sky/Mountain -> ext host) go through the
`cocoon:notify` / `cocoon:request` IPC bridges and
`Element/Cocoon/Source/Protocol/Reverse.ts`, which maps `webview.*` (including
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
[`Mountain`][Mountain] ⛰️ `OutputProvider` reveal/close sender),
share/canonical-URI providers, webview `$onMissingCsp`, native window-handle
changes, workspace folder locations and text-search results, task
`$resolveTask`/`$resolveVariables`/`$findExecutable`/`$jsonTasksSupported` and
problem-matcher start/end notifications, each with its `ExtHost*$*`/
`ExtHostTaskService$*` alias. Senders exist for the status-bar static entries
(startup replay from `StatusBarProvider`), output visibility (`OutputProvider`
reveal/close/dispose reporting the remaining visible channel), webview
`$onMissingCsp` (`WebviewProvider` HTML scan),
`$onDidChangeActiveNativeWindowHandle`
(`Element/Mountain/Configuration/Source/Binary/Main/AppLifecycle/Close.rs` focus
events), `$acceptWorkspaceFolderLocations` (workspace
`getWorkspaceFolderLocations` and folder updates), `$provideCanonicalUri`
(`WorkspaceProvider.ProvideCanonicalURI`, invoked by `IsResourceTrusted` for
non-`file` schemes) and `$handleTextSearchResult`: the `findTextInFiles`
generic-request handler (the Relay wire of
`MainThreadWorkspaceShape.$startTextSearch`) runs `TextSearch` and streams one
`{ requestId, result: IFileMatch }` notification per matched file to
`ExtHostWorkspace$handleTextSearchResult`, returning the `ITextSearchComplete`
shape
(`Element/Mountain/Configuration/Source/RPC/Cocoon/CocoonService/Protocol/ GenericRequest/FindTextInFiles.rs`).
The remaining callbacks are stock-renderer- owned rather than missing
[`Mountain`][Mountain] ⛰️ senders: `MainThreadTask` calls
`$resolveTask`/`$resolveVariables`/`$findExecutable`/`$jsonTasksSupported` on
the native raw path, Sky's non-native task bridge reaches `$resolveVariables`/
`$findExecutable` through Cocoon's dynamic `cocoon:request` bridge, the
workbench `ITaskService` and Sky task bridge own the problem-matcher
notifications, and `MainThreadShare` owns `$provideShare` (Rest's
telemetry-consent rewrite forces `workbench.experimental.share.enabled` off and
Mountain stores the share registrations only). Mountain's `tasks:*` family is
forwarded to the Node tier with no native task resolver; the owning modules
document the ownership. Edit-session-identity senders exist
(`AnnounceWorkspaceFolderIdentity` sends `$onWillCreateEditSessionIdentity`,
`$getEditSessionIdentifier` and `$provideEditSessionIdentityMatch` on folder
additions), comments viewlet exposure/seed/active-thread wiring
(`ICommentService` in `CELExposeAccessor` + `InstallComments`), terminal
shell-integration nonce injection and nonce-matched `isTrusted`
(`TerminalProvider` + `InstallProgressTerminalWorkSpace`), AI settings-search
cancellation (`startAISettingsSearch` `{ cancel: true, searchID }` during or
between provider calls; the in-flight provider call is aborted through a watch
signal -> [`Vine`][Vine] 🌿 `SendRequest::Cancellable` -> `CancelOperation` ->
[`Cocoon`][Cocoon] 🦋 `CancellationTokenStub`), editor-inset view-zone paint
through the exposed `IWebviewService` (`InstallEditorOperations`), the
quick-input `sky://quickpick/hide` / `sky://input-box/hide` channels (the
`sky://` catalog holds 182 wires, including the four `sky://notebook/kernel-*`
wires) and the per-method `ReverseAudit` allowlist (`WorkbenchOnlyReasons`
empty; 15 files / 77 methods in `WorkbenchOnlyFileMethods`). Webview serializer
options are stored on the registration (`WebviewProvider` records the forwarded
`Options` and emits them on `sky://webview/registerSerializer`; the
[`Common`][Common] 🧑🏻‍🏭 trait method accepts `Options: Option<Value>`). Workspace
save targeting exists (`workspace.save(uri)`/`saveAs(uri)` target
`ITextFileService` exposed as `TextFileService`/`textFileService` and
`InstallEditorAndOutput` resolves the payload URI), extension tab/group close
exists (`MainThreadEditors` emits `sky://editor/tab-close` /
`sky://editor/tab-group-close`; `InstallEditorOperations` closes through the
exposed `EditorGroups`), per-tab `AnyInputDTO` descriptors map to `TabInputKind`
by `EditorFlow`, `WorkspaceSymbolProviderRegistry` exposure and quick-open
registration exist, comments snapshot replay works (`sky:comments:snapshot` ->
`CommentsProvider::CommentsSnapshot`), notebook editor-properties/document
change forwarding works, `{ light, dark }` tree icon preservation works
(`iconDark`), search pagination follows a deterministic sort, per-entry
keybinding recovery works, sync `updatedAt`/`data` envelope validation works,
DAP observer routing goes through `ObserveDAPMessage`, localization `{0}`/`{1}`
placeholder substitution works, non-path dialog refusal works, and [`Air`][Air] 🪁
Ed25519 update verification fails closed. Main-window focus/active state is
real: `WindowStateDTO`/`WorkspaceState` track Tauri `WindowEvent::Focused`
through `SetWindowFocused`,
`Element/Mountain/Configuration/Source/Binary/Main/AppLifecycle/Close.rs` sends
`ExtHostWindow$onDidChangeWindowFocus` / `ExtHostWindow$onDidChangeWindowActive`
(plus the existing native-handle notification), and `$getInitialState`
(`Element/Cocoon/Source/Protocol/MainContext.ts` ->
`Element/Mountain/Configuration/Source/Track/Effect/CreateEffectForRequest/WindowUI.rs`)
reads the same recorded state. The editor-inset callbacks
(`ExtHostEditorInsets$*`/`editorInsets.*`), the bare
`$acceptEditorTabModel`/`$acceptTabGroupUpdate`/`$acceptTabOperation` aliases
and the extension test-runner requests
(`$extensionTestsExecute`/`$test_latency`/`$test_up`/`$test_down`) are mapped;
the reverse tables hold 347 notifications and 341 requests (684 distinct keys).
The committed Phase 1a derived parity manifest
`Element/Cocoon/Source/Protocol/Generated/ReverseRoutes.ts` (688 rows, 684
distinct keys) is rendered by `Maintain Codegen Reverse` from the policy's
authored tables plus [`Rest`][Rest] ⛱️ proxies/schemas and a sender scan;
`Element/Cocoon/Source/Protocol/Generated/ReversePolicy.ts` holds the generated
`RouteFacts` output alongside `RouteKeyGroups` (407), `RouteBindings` (207) and
`RouteKindOverrides` (49); `Element/Cocoon/Test/Protocol/ReverseRoutes.test.ts`
checks parity with the live tables and
`Element/Cocoon/Test/Protocol/ReverseAudit.test.ts` reads the shared policy. The
[`Sky`][Sky] 🌌 notebook kernel/execution bridge and workbench cell-edit
forwarding exist (with kind-1 `ModelChange` cell-output buffer revival in
[`Cocoon`][Cocoon] 🦋), alongside commenting-range caching with notebook-cell
handling, end-to-end dialog options, init-data
`ResolveLanguage`/`ResolveURIScheme`, terminal default-profile init,
`asExternalUri` tunnel/`UriComponents` replies, SCM unknown-handle refusals,
Linux `notify-send` toasts, [`Maintain`][Maintain] 💪🏻 updater minisign
key-id/thumbprint/API-key notarization, [`Cocoon`][Cocoon] 🦋 Relay reset on port
close, and [`Rest`][Rest] ⛱️ `vsda` omission; the reverse tables hold 347
notifications / 341 requests (684 keys). [`Mountain`][Mountain] ⛰️ dispatches
both IPC bridges in
`Element/Mountain/Configuration/Source/IPC/WindServiceHandlers/DispatchMatch.rs`.

**`Element/Vine/Proto/Vine.proto`**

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
> [`Mountain`][Mountain] ⛰️'s `GenericRequest` dispatcher routes explicit method
> names first and falls back to `Track` (`Passthrough`) for methods claimed by
> `EffectClaims`; unclaimed methods answer `-32601` ("Method '<method>' not
> found"). Handler atoms read parameters through
> `Element/Mountain/Configuration/Source/RPC/Cocoon/CocoonService/Protocol/GenericRequest/Parameters.rs`,
> which accepts both the object shape and the MainThread positional-array shape
> ([`Cocoon`][Cocoon] 🦋's `RelayParameters` normalizes the common methods to
> objects).
>
> `Track` has 29 domains (`MainThread` at index 28, `SCM` at 19,
> `Authentication` at 27). The generated `EffectClaims` table has 659 rows (645
> `Exact` + 14 `Prefix`/`Suffix`/`Gate`), `MainThread` owns 388 claims, and all
> 565 `MainThread` methods are covered by 39 explicit `GenericRequest` routes
> plus 526 `Track`-claimed methods. `Registration::Const` has 37 snake-case
> registration rows; the camelCase MainThread registration wires come from the
> generated `MainThreadOwnership::Rows` table, and `ILanguageFeaturesService`
> maps 32 provider variants.
> `Element/Mountain/Configuration/Source/Environment/Language/LanguageFeatureProvider`
> gained 7 provider dispatch paths and 9 modules.
>
> Surface dispatch precedence is manual tile -> `RPC::Family` -> `Override` row
> -> `Relay` `Passthrough` fallback; no `SurfaceNative` replay row is
> fabricated.
> `Element/Maintain/DeriveTransport/Source/Transport/Project/ ExtensionAPI.rs`
> classifies every `VSCodeAPI/<namespace>/<member>` surface from the typed
> `ExtensionAPI/Policy.rs` rows and the Mountain manual-tile contracts, and
> `SurfaceRows::Ensure` emits `Generated/<Surface>` rows (one per typed surface,
> `Provider` `Passthrough`, state `ProductTile`) and `Override/<Surface>` rows
> (state `ProductTile`, row kind `Override`, typed `Reason` and `Evidence`) into
> the canonical `SurfaceDescriptor` `Container<SurfaceKind>` rows. The 221
> classified `VSCodeAPI` members are 47 `Native` (manual tiles with a `Resolve`
> effect), 3 `Relay` (manual tiles with a `Relay` effect: `workspace/applyEdit`,
> `workspace/openTextDocument`, `workspace/saveAll`), 170 `Discard` with typed
> `StockExtHost:*` reasons (events, registrations, factories, plain members) and
> 1 explicit `Passthrough` (`VSCodeAPI/env/openExternal`,
> `HostBoundary:OpenExternal`).
> `Element/Mountain/Configuration/Source/Tile/Registry/Tiles.rs` has 51 manual
> tiles, including `commands/getCommands`, `window/showWarningMessage`,
> `window/showErrorMessage`, `workspace/applyEdit` and `workspace/saveAll`; the
> override partition is 47 `Native` / 3 `Relay` over the 51 manual tiles.

---

## Tier-Gated Implementation ⚙️

[**Land**][Land] 🏞️ uses a configuration-driven selection mechanism for
capabilities that have multiple implementation strategies. Each capability is
assigned a tier value in `.env.Land`:

| Capability            | Tier Values                                                          | Purpose                                                           |
| --------------------- | -------------------------------------------------------------------- | ----------------------------------------------------------------- |
| `FileSystem`          | `Layer2` (gRPC), `Layer3` (native in-language), `Layer4` (pure Rust) | File system access strategy                                       |
| `RemoteProcedureCall` | `gRPC`, `SharedMemory`                                               | IPC transport mechanism                                           |
| `FileWatcher`         | `Layer4`, `Stub`                                                     | File system change notification                                   |
| `Glob`                | JavaScript, Native (`globset` Rust)                                  | Glob pattern compilation                                          |
| `Telemetry`           | `Synchronous`, `Batched`, `Off`                                      | OTLP span dispatch strategy; release builds compile telemetry out |
| `HTTPProxy`           | `HandRolled`, `Hyper`                                                | HTTP client implementation                                        |

The tier selection propagates through every Element's build system
simultaneously. See [Tier-Gated Implementation
Selection][TierGatedImplementationSelectionDoc] for the full propagation
workflow.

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
    Wind->>Mountain: Tauri invoke('MountainIPCInvoke', { method: 'file:readFile' })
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
    Wind->>Mountain: Tauri invoke('MountainIPCInvoke', { method: 'language:provideHover' })
    Mountain->>Cocoon: Vine.CocoonService/ProcessMountainRequest ($provideHover)
    Cocoon->>Cocoon: Vanilla ext host invokes HoverProvider
    Cocoon-->>Mountain: GenericResponse (markdown content)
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
    Wind->>Mountain: Tauri invoke('MountainIPCInvoke', { method: 'configuration:update' })
    Mountain->>Mountain: Update AppState, persist to settings.json
    Mountain-->>Wind: Tauri event 'configuration-changed'
    Mountain-->>Cocoon: Reverse configuration.changed route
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

The tracked shim lives in `Element/Wind/Source/Shim/` and is gated by `TierShim`
(default `None`). Each layer names the file that installs it:

| Layer                | Tier | Scope                                                                                  | Location                                         |
| -------------------- | ---- | -------------------------------------------------------------------------------------- | ------------------------------------------------ |
| Swallow map          | 🔵   | IPC method patterns; first matching rule wins                                          | `Element/Wind/Source/Shim/SwallowMap.ts`         |
| Redirect bus         | 🔵   | Dispatches swallowed IPC methods to registered handlers                                | `Element/Wind/Source/Shim/RedirectBus.ts`        |
| IPC interceptor      | 🔵   | Gates `MountainIPCInvoke` calls through `SwallowMap` and `RedirectBus`                 | `Element/Wind/Source/Shim/IPCInterceptor.ts`     |
| Event interceptor    | 🔵   | Redirects swallowed DOM `EventTarget` listeners                                        | `Element/Wind/Source/Shim/EventInterceptor.ts`   |
| Async proxy          | 🔵   | Batches zero-delay timers, animation frames and idle callbacks                         | `Element/Wind/Source/Shim/AsyncProxy.ts`         |
| Quick input redirect | 🔵   | Answers `quickInput:showQuickPick` and `quickInput:showInputBox` through the workbench | `Element/Wind/Source/Shim/QuickInputRedirect.ts` |
| Service redirects    | 🔵   | Forwards configuration, keybinding, notification, product and gallery families         | `Element/Wind/Source/Shim/ServiceRedirects.ts`   |
| Network proxy        | 🔵   | No-op; telemetry and `vscode-file://` rewrites live in [`Rest`][Rest] ⛱️               | `Element/Wind/Source/Shim/NetworkProxy.ts`       |
| Gate                 | 🔵   | `TierShim` boolean flags                                                               | `Element/Wind/Source/Shim/Gate.ts`               |

### Rust Side 🦀

[`Mountain`][Mountain] ⛰️'s
`Element/Mountain/Configuration/Source/Shim/SwallowMap.rs` provides IPC-level
pattern matching.
`Element/Mountain/Configuration/Source/IPC/WindServiceHandlers/DispatchMatch.rs`
checks the SwallowMap before routing commands.
`Element/Mountain/Configuration/Source/Track/Effect/CreateEffectForRequest/Shim/Matches.rs`
gets first priority in the gRPC domain chain.

**`Element/Mountain/Configuration/Source/Track/Effect/CreateEffectForRequest/Shim/Matches.rs`**

```rust
pub fn Fn(_method:&str) -> bool { Gate::Enabled::Fn() }
```

> [!NOTE]
>
> Returning the gate state unconditionally is what places this module ahead of
> every other domain in the chain.

**`Element/Mountain/Configuration/Source/Shim/SwallowMap/SwallowAction.rs`**

```rust
pub enum Enum {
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

- [BuildPipeline][BuildPipelineDoc] - Full build pipeline from env files to
  binary artifacts
- [EditorCore][EditorCoreDoc] - Editor workbench adaptation and
  [`Wind`][Wind] 🍃 service layer
- [Polyfills][PolyfillsDoc] - Compatibility shims and initialization layers
- [RustInfrastructure][RustInfrastructureDoc] - `Rust` backend component
  internals
- [InterComponentProtocol][InterComponentProtocolDoc] - `gRPC` protocol
  specification
- [Building][BuildingDoc] - Build instructions and prerequisites
- [BuildMatrix][BuildMatrixDoc] - Build variant profile reference
- [EnvironmentVariables][EnvironmentVariablesDoc] - Complete env var reference
- [Workflow/][WorkflowDirDoc] - Detailed component interaction workflows
- [VSCode-API-Coverage-Matrix][VSCodeAPICoverageMatrixDoc] - `vscode.*` API
  implementation status per namespace

### Sibling Paths Within This Directory 📖

Every document above is linked by its canonical `tree/Current` URL. All of them
are also siblings of this file inside
[Documentation/GitHub/][GitHubDocumentationDir], so the same targets resolve
locally when the repository is checked out:

| Document                   | Local sibling path                                                                  |
| -------------------------- | ----------------------------------------------------------------------------------- |
| BuildPipeline              | [BuildPipeline.md][BuildPipelineDoc]                                                |
| EditorCore                 | [EditorCore.md][EditorCoreDoc]                                                      |
| Polyfills                  | [Polyfills.md][PolyfillsDoc]                                                        |
| RustInfrastructure         | [RustInfrastructure.md][RustInfrastructureDoc]                                      |
| InterComponentProtocol     | [InterComponentProtocol.md][InterComponentProtocolDoc]                              |
| Building                   | [Building.md][BuildingDoc]                                                          |
| BuildMatrix                | [BuildMatrix.md][BuildMatrixDoc]                                                    |
| EnvironmentVariables       | [EnvironmentVariables.md][EnvironmentVariablesDoc]                                  |
| Workflow index             | [Workflow/][WorkflowDirDoc]                                                         |
| Tier-Gated Selection       | [Workflow/TierGatedImplementationSelection.md][TierGatedImplementationSelectionDoc] |
| VSCode-API-Coverage-Matrix | [VSCode-API-Coverage-Matrix.md][VSCodeAPICoverageMatrixDoc]                         |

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
[Water]: https://github.com/CodeEditorLand/Water
[Wind]:
	https://github.com/CodeEditorLand/Wind/blob/Current/Documentation/GitHub/README.md
[Worker]:
	https://github.com/CodeEditorLand/Worker/blob/Current/Documentation/GitHub/README.md
[BuildMatrixDoc]:
	https://github.com/CodeEditorLand/Land/blob/Current/Documentation/GitHub/BuildMatrix.md
[BuildPipelineDoc]:
	https://github.com/CodeEditorLand/Land/blob/Current/Documentation/GitHub/BuildPipeline.md
[BuildingDoc]:
	https://github.com/CodeEditorLand/Land/blob/Current/Documentation/GitHub/Building.md
[CommonWorkbenchIPCSource]:
	https://github.com/CodeEditorLand/Common/tree/Current/Configuration/Source/Workbench/IPC
[ContainerCarrierAlgebraDoc]:
	https://github.com/CodeEditorLand/Land/blob/Current/Documentation/GitHub/ContainerCarrierAlgebra.md
[EditorCoreDoc]:
	https://github.com/CodeEditorLand/Land/blob/Current/Documentation/GitHub/EditorCore.md
[ElementIndexDoc]: https://github.com/CodeEditorLand/Land/tree/Current/Element
[EnvironmentVariablesDoc]:
	https://github.com/CodeEditorLand/Land/blob/Current/Documentation/GitHub/EnvironmentVariables.md
[GitHubDocumentationDir]:
	https://github.com/CodeEditorLand/Land/tree/Current/Documentation/GitHub
[InterComponentProtocolDoc]:
	https://github.com/CodeEditorLand/Land/blob/Current/Documentation/GitHub/InterComponentProtocol.md
[PolyfillsDoc]:
	https://github.com/CodeEditorLand/Land/blob/Current/Documentation/GitHub/Polyfills.md
[RustInfrastructureDoc]:
	https://github.com/CodeEditorLand/Land/blob/Current/Documentation/GitHub/RustInfrastructure.md
[TierGatedImplementationSelectionDoc]:
	https://github.com/CodeEditorLand/Land/blob/Current/Documentation/GitHub/Workflow/TierGatedImplementationSelection.md
[VSCodeAPICoverageMatrixDoc]:
	https://github.com/CodeEditorLand/Land/blob/Current/Documentation/GitHub/VSCode-API-Coverage-Matrix.md
[WorkflowDirDoc]:
	https://github.com/CodeEditorLand/Land/tree/Current/Documentation/GitHub/Workflow
