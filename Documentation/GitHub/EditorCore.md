# Editor Core: Workbench Adaptation

How [**Land**][Land] 🏞️ adapts the VS Code workbench to run inside a `Tauri`
WebView. It covers the [`Wind`][Wind] 🍃 service layer architecture, workbench
variant system, command dispatch, and the VS Code API coverage split across
[`Mountain`][Mountain] ⛰️, [`Cocoon`][Cocoon] 🦋, and
[`Sky`][Sky] 🌌/[`Wind`][Wind] 🍃.

Each section below restates its own context, so the document survives being read
out of order. Repo-relative paths name files in this working tree; canonical
links point at the `Current` branch of the repository that owns the file.

[**Land**][Land] 🏞️ comprises 17 Elements; [`Rest`][Rest] ⛱️ owns the compiled
VS Code tree consumed by [`Cocoon`][Cocoon] 🦋 and [`Sky`][Sky] 🌌.
[`Cocoon`][Cocoon] 🦋's default path is a single-process `Node.js` host of the
vanilla VS Code `extensionHostProcess.js` from [`Rest`][Rest] ⛱️; the `Child`,
[`Worker`][Worker] 🍩 and `Stdio` hosting variants remain available.
[`Grove`][Grove] 🌳 is the `Rust`/`WASM` extension host (`Wasmtime` sandbox).
[`Wind`][Wind] 🍃 is the `Electron`→`Tauri` compatibility layer. [`Sky`][Sky] 🌌
has ten shells, one shared `Element/Sky/Source/Function/CSP.ts`, and a
`SkyBridge` with 182 `sky://` channels in the generated
`Element/Sky/Source/Function/Generated/SkyChannels.ts` (excluded from CI for
now). [`Water`][Water] 💧 is a retired research archive excluded from the root
Cargo workspace; [`Maintain`][Maintain] 💪🏻 owns generation: `Codegen Protocol`,
`Codegen Surface` and `Codegen LanguageFeatureSurface` emit
[`Mountain`][Mountain] ⛰️'s `Element/Mountain/Configuration/Generated/Surface/`
tree and `Element/Vine/Configuration/Generated/`; `Codegen Reverse` and
`Codegen MainThreadProtocol` emit `Element/Cocoon/Source/Protocol/Generated/`.
[`Maintain`][Maintain] 💪🏻 also owns the build/update/format CLI, while each
Element keeps its own build/smoke scripts (`prepublishOnly.sh`, and `Run.sh`
where present). Telemetry is OTLP-only and dev opt-in; release builds compile
telemetry out.

---

## Table of Contents 📑

1. [Workbench Architecture](#workbench-architecture)
2. [Wind Service Layer](#wind-service-layer)
3. [Service Composition and Transport](#service-composition-and-transport)
4. [Workbench Variants](#workbench-variants)
5. [Command Dispatch System](#command-dispatch-system)
6. [Editor Service Architecture](#editor-service-architecture)
7. [VS Code API Coverage Strategy](#vs-code-api-coverage-strategy)
8. [Related Documentation](#related-documentation)

---

## Workbench Architecture 🏗️

**What the workbench does:** it renders the editor surface - Activity Bar, Side
Bar, Editor Part, Status Bar and Panel - and owns the service graph that every
other UI component resolves against.

The VS Code workbench is the core UI framework that renders the editor
interface. In VS Code's Electron architecture, the workbench runs in the
renderer process and communicates with the main process via Electron IPC.

[**Land**][Land] 🏞️ replaces this IPC layer with `Tauri` commands and events
while keeping the workbench UI code substantially unchanged. The UI tree is
upstream code; the transport underneath it is not.

### Architecture Comparison 🏗️

**What this mapping does:** it pairs each Electron facility VS Code depends on
with the [**Land**][Land] 🏞️ component that replaces it, so a contributor
tracing a subsystem knows which repository to open.

| Aspect            | VS Code (Electron)           | Land (Tauri)                                               |
| ----------------- | ---------------------------- | ---------------------------------------------------------- |
| Main process      | Electron Main                | [`Mountain`][Mountain] ⛰️ (`Rust`)                         |
| Renderer process  | Electron Renderer            | `Tauri` WebView                                            |
| IPC mechanism     | Electron ipcRenderer/ipcMain | `Tauri` invoke/event                                       |
| Preload           | electron preload.js          | [`Wind`][Wind] 🍃 `Element/Wind/Source/Preload.ts`         |
| Extension host    | Child Node process           | [`Cocoon`][Cocoon] 🦋 (Node.js extension host via `Relay`) |
| File system       | Node.js fs module            | [`Mountain`][Mountain] ⛰️ native `Rust` fs                 |
| Native dialogs    | Electron dialog API          | `Tauri` dialog plugin                                      |
| Window management | Electron BrowserWindow       | `Tauri` Window                                             |

The [`Wind`][Wind] 🍃 column resolves to [`Wind/Source/`][WindSourceDoc], the
[`Mountain`][Mountain] ⛰️ column to the [`Mountain`][Mountain] ⛰️ repository,
and the extension host column to [`Cocoon`][Cocoon] 🦋.

### Workbench Loading Sequence 🚀

**What the loading sequence does:** it carries the WebView from a cold Astro
page to a painted workbench, installing the preload bridge before any workbench
code is allowed to run.

**`Workbench loading sequence`**

```mermaid
sequenceDiagram
    participant WebView as Tauri WebView
    participant Preload as Preload.ts
    participant Bundle as Workbench Bundle
    participant Install as Wind Install.ts
    participant Service as TauriMainProcessService
    participant Workbench as VS Code Workbench

    WebView->>Preload: Load index.html (Astro page)
    Preload->>Preload: Execute synchronously
    Preload-->>WebView: Dispatch land-preload-ready
    WebView->>Bundle: Load from @codeeditorland/rest
    Bundle->>Install: Install window.vscode globals and host seam
    Install->>Service: Resolve Route record and channel routes
    Service->>Workbench: Instantiate new Workbench(...)
    Workbench->>Workbench: Workbench.startup()
    Workbench->>UI: Render Activity Bar
    Workbench->>UI: Render Side Bar
    Workbench->>UI: Render Editor Part
    Workbench->>UI: Render Status Bar
    Workbench->>UI: Render Panel
    UI->>Service: Channel calls through IMainProcessService
```

> [!NOTE]
>
> The diagram traces one cold start: the preload stage runs synchronously and
> announces itself, then the bundle installs the preload globals and transport,
> and `Workbench.startup()` paints the five UI parts.

### Preload Handshake 🔌

**What the preload stage does:** it installs the `Electron`-shaped bridge onto
the WebView global scope and then fires a single DOM event that tells the
workbench bundle the bridge is ready to use.

**[`Wind/Source/Preload.ts`][WindSourcePreload]**

```ts
// Final line of the synchronous preload stage - the bundle waits on this.
window.dispatchEvent(new Event("land-preload-ready"));
```

> [!NOTE]
>
> Nothing in the workbench bundle may call `Tauri` before this event fires,
> which is why the preload stage is synchronous rather than deferred.

---

## [`Wind`][Wind] 🍃 Service Layer 🧩

**What the [`Wind`][Wind] 🍃 service layer does:** it supplies the service
implementations the workbench resolves at startup, standing in for VS Code's
Electron-backed services with ones that call [`Mountain`][Mountain] ⛰️ across
the `Tauri` boundary.

[`Wind`][Wind] 🍃 is the `Electron` → `Tauri` compatibility layer. It supplies
the `Electron`-shaped surface the workbench expects and translates channel calls
into `Tauri` IPC, the renderer `gRPC` client, or the [`Cocoon`][Cocoon] 🦋
bridge. Its tracked modules group by responsibility:

| Module group         | Location                                                                                          | Role                                                                                                                                        |
| -------------------- | ------------------------------------------------------------------------------------------------- | ------------------------------------------------------------------------------------------------------------------------------------------- |
| Preload              | `Element/Wind/Source/Preload.ts`                                                                  | Installs `window.vscode`, `ipcRenderer`, `context`, `process` and `webFrame`; dispatches `land-preload-ready`.                              |
| Install              | `Element/Wind/Source/Function/Install/Function/Install.ts`                                        | Installs the preload globals and host seam for [`Sky`][Sky] 🌌.                                                                             |
| Main-process service | `Element/Wind/Source/Service/TauriMainProcessService.ts`                                          | Barrel for `IMainProcessService`/`IChannel`; implementation under `Element/Wind/Source/Service/TauriMainProcessService/`.                   |
| Channel routing      | `Element/Wind/Source/IPC/ChannelRoute.ts`, `Element/Wind/Source/IPC/ChannelRouteMap.ts`           | Resolves a channel name to its [`Mountain`][Mountain] ⛰️ route prefix.                                                                      |
| Route manifest       | `Element/Wind/Source/Configuration/Route.ts`, `Element/Wind/Source/Configuration/RouteCatalog.ts` | Resolves the single Route record and the R1-R43 catalog; [`Sky`][Sky] 🌌 consumes it through `@codeeditorland/wind`.                        |
| Shim                 | `Element/Wind/Source/Shim/`                                                                       | `TierShim`-gated `SwallowMap`, `RedirectBus`, `IPCInterceptor`, `EventInterceptor`, `AsyncProxy`, `QuickInputRedirect`, `ServiceRedirects`. |

> [!NOTE]
>
> [`Sky`][Sky] 🌌's bridge lives in `Element/Sky/Source/Function/Sky/Bridge.ts`;
> it prunes duplicate installs behind a `RegisteredChannels` guard, declares the
> `__CEL_SERVICES__` bag in
> `Element/Sky/Source/Function/Sky/Bridge/Services.d.ts`, and installs
> `SkyBridge` over the route-selected renderer bridge. `SkyBridge` carries 182
> `sky://` channels.

### Service Catalog 🧩

**What the catalog does:** it names every service domain the workbench can
resolve and the service name it is resolved by, grouped so a reader can find the
owner of a capability without reading the whole list.

#### Core Infrastructure

| Service                   | Name                   | Purpose                                                        |
| ------------------------- | ---------------------- | -------------------------------------------------------------- |
| IPC                       | `IPC`                  | `Tauri` command invocation and event subscription              |
| Configuration             | `Configuration`        | Read/write settings via [`Mountain`][Mountain] ⛰️              |
| Environment               | `Environment`          | OS environment variables and paths                             |
| [`Mountain`][Mountain] ⛰️ | [`Mountain`][Mountain] | `gRPC`-level communication with [`Mountain`][Mountain] backend |
| MountainSync              | `MountainSync`         | Synchronous state snapshot from [`Mountain`][Mountain] ⛰️      |
| Log                       | `Log`                  | Structured logging                                             |

#### Editor Services

| Service             | Name                | Purpose                                                |
| ------------------- | ------------------- | ------------------------------------------------------ |
| [Editor][Editor] 💻 | [`Editor`][Editor]  | Text editor creation, focus, layout management         |
| TextModel           | `TextModel`         | Document model creation and management                 |
| TextModelResolver   | `TextModelResolver` | Resolve text models from URI references                |
| CodeEditor          | `CodeEditor`        | Monaco editor widget wrapping                          |
| CodeEditorService   | `CodeEditorService` | Editor decoration, suggestion, and widget coordination |
| BulkEdit            | `BulkEdit`          | Multi-document text editing                            |
| UndoRedo            | `UndoRedo`          | Undo/redo stack management                             |

#### File System Services

| Service     | Name          | Purpose                                                        |
| ----------- | ------------- | -------------------------------------------------------------- |
| FileService | `FileService` | File read/write/delete/copy/move via [`Mountain`][Mountain] ⛰️ |
| FileDialog  | `FileDialog`  | Native OS file dialogs via `Tauri`                             |
| Workspace   | `Workspace`   | Workspace root resolution and folder management                |

#### Window and UI Services

| Service      | Name           | Purpose                                                  |
| ------------ | -------------- | -------------------------------------------------------- |
| Window       | `Window`       | Window state (fullscreen, maximized, minimized)          |
| Dialog       | `Dialog`       | Message boxes, input boxes via [`Mountain`][Mountain] ⛰️ |
| Notification | `Notification` | Toast notifications and progress indicators              |
| Progress     | `Progress`     | Long-running operation progress UI                       |
| Views        | `Views`        | View container management (sidebar, panel)               |

#### Clipboard Services

| Service       | Name            | Purpose                                                   |
| ------------- | --------------- | --------------------------------------------------------- |
| Clipboard     | `Clipboard`     | System clipboard read/write via [`Mountain`][Mountain] ⛰️ |
| LiveClipboard | `LiveClipboard` | Real-time clipboard monitoring                            |

#### Terminal Services

| Service         | Name              | Purpose                                             |
| --------------- | ----------------- | --------------------------------------------------- |
| Terminal        | `Terminal`        | Integrated terminal creation and management         |
| TerminalProcess | `TerminalProcess` | PTY process lifecycle via [`Mountain`][Mountain] ⛰️ |

#### Extension Integration Services

| Service             | Name                  | Purpose                                                        |
| ------------------- | --------------------- | -------------------------------------------------------------- |
| ExtensionManagement | `ExtensionManagement` | Extension install/uninstall/list via [`Mountain`][Mountain] ⛰️ |
| ExtensionScanner    | `ExtensionScanner`    | Scan filesystem for installed extensions                       |
| ExtensionsWorkbench | `ExtensionsWorkbench` | Extensions view in sidebar                                     |

#### Storage Services

| Service       | Name            | Purpose                                         |
| ------------- | --------------- | ----------------------------------------------- |
| Storage       | `Storage`       | Key-value storage (global and workspace scoped) |
| StorageClient | `StorageClient` | Remote storage synchronization                  |
| SecretStorage | `SecretStorage` | OS keychain-backed secrets                      |

#### Other Services

| Service       | Name            | Purpose                                                   |
| ------------- | --------------- | --------------------------------------------------------- |
| CustomEditor  | `CustomEditor`  | Custom (webview-based) editor support                     |
| Keybinding    | `Keybinding`    | Keyboard shortcut resolution                              |
| SCM           | `SCM`           | Source Control Management integration                     |
| Search        | `Search`        | File search and text search via [`Mountain`][Mountain] ⛰️ |
| Task          | `Task`          | Task execution and management                             |
| Timeline      | `Timeline`      | File timeline (local history)                             |
| Webview       | `Webview`       | Webview panel management                                  |
| Accessibility | `Accessibility` | Screen reader support via OS APIs                         |
| Lifecycle     | `Lifecycle`     | Application lifecycle events                              |

### Transport Modules 🔌

**What these modules do:** they carry the traffic the service catalog above
describes - one file resolves a channel name to a [`Mountain`][Mountain] ⛰️
route, one performs the invoke, and one answers the channels [**Land**][Land] 🏞️
does not implement.

| File                                                                                    | Role                                                                                                                                                                                                                      |
| --------------------------------------------------------------------------------------- | ------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- |
| `Element/Wind/Source/Service/TauriMainProcessService.ts`                                | Barrel for the `IMainProcessService`/`IChannel` bridge; implementation in `Element/Wind/Source/Service/TauriMainProcessService/`.                                                                                         |
| `Element/Wind/Source/Service/TauriMainProcessService/Service/TauriChannel.ts`           | Per-channel dispatch: stubs, tier selection, `MountainIPCInvoke`/`cocoon:request`/Mist WebSocket.                                                                                                                         |
| `Element/Wind/Source/Service/TauriMainProcessService/Dispatch/TauriMountainDispatch.ts` | Tauri `MountainIPCInvoke` dispatch through the correlation seam.                                                                                                                                                          |
| `Element/Wind/Source/Service/gRPCChannelClient.ts`                                      | `Vine.RendererService` client for `Transport=VinegRPC\|VinegRPCWeb`.                                                                                                                                                      |
| `Element/Wind/Source/Service/MistWebSocketTransport.ts`                                 | [`Mist`][Mist] 🌫️ WebSocket transport, gated off by default.                                                                                                                                                             |
| `Element/Wind/Source/Service/Correlation.ts`                                            | Correlation id, cancellation and timeout race.                                                                                                                                                                            |
| `Element/Wind/Source/IPC/ChannelRoute.ts`                                               | Maps a VS Code channel name to a [`Mountain`][Mountain] ⛰️ route prefix.                                                                                                                                                  |
| `Element/Wind/Source/IPC/ChannelRouteMap.ts`                                            | Generated alias, tier and swallow mirrors of the [`Common`][Common] 🧑🏻‍🏭 channel registry.                                                                                                                             |
| `Element/Wind/Source/IPC/Channel.ts`, `Element/Wind/Source/IPC/ChannelRoute.ts`         | Refusal sentinel: there is no stub table; every channel routes to [`Mountain`][Mountain] ⛰️ or [`Cocoon`][Cocoon] 🦋, and an unhandled channel rejects with a `PromiseError` carrying the `202` `__IPC_ERROR__` sentinel. |
| `Element/Wind/Source/Transport/Codec.ts`                                                | Hand-written proto3 codec and gRPC framing.                                                                                                                                                                               |

**`Element/Wind/Source/Service/TauriMainProcessService/Dispatch/TauriMountainDispatch.ts`**

```ts
// One Tauri hop to a Mountain handler through the correlation seam.
return await RequestWithCorrelation<T>(
	invoke as InvokeFn,
	Method,
	Params,
	Options as Cancellation,
);
```

> [!NOTE]
>
> `TauriChannel.call` is the single dispatch point every channel call funnels
> through, which is what makes the tier overrides below able to redirect traffic
> centrally.

---

## Service Composition and Transport 🧩

**What composition does:** it wires the preload globals, the route record, the
channel router and the transport seam into one path from a workbench channel
call to [`Mountain`][Mountain] ⛰️ or [`Cocoon`][Cocoon] 🦋.

[`Wind`][Wind] 🍃 composes these pieces at load time:

1. `Element/Wind/Source/Preload.ts` installs `window.vscode` and the
   `ipcMessagePort` handshake.
2. `Element/Wind/Source/Function/Install/Function/Install.ts` installs the
   preload globals and the host invoke seam (`TauriBridge`, `gRPCBridge` or
   `BrowserBridge`).
3. `Element/Wind/Source/Configuration/Route.ts` resolves the single Route record
   and `Element/Wind/Source/Configuration/RouteCatalog.ts` holds the R1-R43
   catalog.
4. `Element/Wind/Source/Service/TauriMainProcessService.ts` creates one
   `IChannel` per workbench channel, resolving its route prefix with
   `Element/Wind/Source/IPC/ChannelRoute.ts`.
5. `TauriChannel.call` checks stubs, selects the tier, and dispatches to
   `MountainIPCInvoke`, `Vine.RendererService`, the `cocoon:request` bridge or
   the [`Mist`][Mist] 🌫️ WebSocket transport.

### Transport Composition 🧩

**What the transport graph does:** it shows which module owns each hop from the
[`Sky`][Sky] 🌌 page to the backend.

**`Transport composition`**

```mermaid
graph TB
    Sky[Sky entry point<br/>index.astro] --> Preload[Wind Preload.ts]
    Preload --> Install[Wind Install.ts]
    Install --> Service[TauriMainProcessService]
    Service --> Route[Configuration/Route.ts]
    Service --> ChannelRoute[IPC/ChannelRoute.ts]
    Service --> TauriDispatch[TauriMountainDispatch]
    Service --> gRPC[gRPCChannelClient]
    Service --> Cocoon[cocoon:request]
    Service --> Mist[Mist WebSocket transport]
    TauriDispatch --> Mountain[MountainIPCInvoke]
    gRPC --> MountaingRPC[Vine.RendererService]
    Route --> Catalog[Configuration/RouteCatalog.ts]
```

> [!NOTE]
>
> The route record selects the renderer bridge; `TauriBridge` wraps the host
> `invoke`/`listen`, `gRPCBridge` maps `MountainIPCInvoke` to
> `RendererService.Call` and `listen` to `RendererService.Watch`, and
> `BrowserBridge` uses `__LAND_BROWSER_HOST__`.

### Route Resolution 🗺️

**What resolution does:** it resolves one Route record from the flat manifest
fields (`LandRoute`, `LandShell`, `LandWorkbench`, `LandExtensionHost`,
`LandTransport`, `LandCompile`, `LandVariant`, `LandProfile`, `LandFlavor`) or
from the build environment (`Variant`, `TierExtensionHost`, `ProductFlavor`,
`Tier*`).

- `Route` is the one record [`Wind`][Wind] 🍃 consumes: `Name`, `Variant`,
  `Shell`, `Workbench`, `ExtensionHost`, `Transport`, `Compile`,
  `ProductFlavor`, `Flavor`, `Tiers` and `Digest`.
- `RouteCatalog` maps R1-R43 to one catalog entry with its shell, workbench,
  extension-host, transport and compile shape plus its status.
- [`Sky`][Sky] 🌌 consumes the same record through `@codeeditorland/wind`; its
  `Shell/RouteShell` maps the ten shells onto [`Wind`][Wind] 🍃's Route catalog.

### Channel Dispatch 🧩

**What channel dispatch does:** it resolves one channel call through stubs, tier
selection and the transport seam.

- `TauriChannel.call` resolves the route prefix and builds `Params` from the
  argument.
- There is no stub table; unhandled channels reject with a `PromiseError`
  carrying the `202` `__IPC_ERROR__` sentinel.
- `Node` routes to [`Cocoon`][Cocoon] 🦋 through `cocoon:request`;
  `NodeDeferred` tries [`Mountain`][Mountain] ⛰️ first and falls back to
  [`Cocoon`][Cocoon] 🦋 on `undefined`; `WebSocket` routes to [`Mist`][Mist] 🌫️
  when `TierWebSocket` is not `Disabled`; otherwise the call goes to
  `MountainIPCInvoke`.
- Every request goes through the `MountainDispatch` seam: the default
  `TauriMountainDispatch` sends `MountainIPCInvoke` via
  `RequestWithCorrelation`, while `CreategRPCMountainDispatch(client)` sends the
  same methods through `Vine.RendererService.Call`/`Notify`.
- `Element/Wind/Source/Service/Correlation.ts` attaches the correlation id and
  races the request against a signal, token or timeout.

### TierIPC Routing ⚙️

**What TierIPC routing does:** it chooses, per call, whether a channel
invocation is served by [`Mountain`][Mountain] ⛰️ in `Rust` or forwarded to
[`Cocoon`][Cocoon] 🦋 over `gRPC` - and it lets individual subsystems opt out of
the global default.

[`Wind`][Wind] 🍃 resolves `TierIPC` and the per-subsystem `Tier*` values from
the Route record when it loads (from `.env.Land` via `turbo.json` `globalEnv`).
The per-subsystem overrides (`TierTerminal`, `TierSCM`, `TierStorage`, etc.) let
individual channels route independently.

| Value                     | Behaviour                                                                                                                            |
| ------------------------- | ------------------------------------------------------------------------------------------------------------------------------------ |
| [`Mountain`][Mountain] ⛰️ | Default. All `channel.call()` invocations route to [`Mountain`][Mountain] via Tauri `MountainIPCInvoke`.                             |
| `NodeDeferred`            | [`Mountain`][Mountain] ⛰️ first; if [`Mountain`][Mountain] returns `undefined` or has no handler, falls through to `cocoon:request`. |
| `Node`                    | All calls bypass [`Mountain`][Mountain] ⛰️ and go directly to [`Cocoon`][Cocoon] 🦋 via the `cocoon:request` gRPC bridge.            |

Per-subsystem tier variables (all default to [`Mountain`][Mountain] ⛰️ unless
noted):

| Variable               | Default                   | Channels governed                                            |
| ---------------------- | ------------------------- | ------------------------------------------------------------ |
| `TierTerminal`         | [`Mountain`][Mountain] ⛰️ | `terminal`, `localPty`                                       |
| `TierSCM`              | [`Mountain`][Mountain] ⛰️ | `git` (localGit)                                             |
| `TierDebug`            | [`Mountain`][Mountain] ⛰️ | `extensionHostStarter`, `extensionhostdebugservice`          |
| `TierLanguageFeatures` | [`Mountain`][Mountain] ⛰️ | `language`, `languages`                                      |
| `TierSearch`           | [`Mountain`][Mountain] ⛰️ | `search`                                                     |
| `TierOutputChannel`    | [`Mountain`][Mountain] ⛰️ | `output`                                                     |
| `TierNativeHost`       | [`Mountain`][Mountain] ⛰️ | `nativeHost`                                                 |
| `TierTreeView`         | [`Mountain`][Mountain] ⛰️ | `tree`                                                       |
| `TierStorage`          | [`Mountain`][Mountain] ⛰️ | `storage`                                                    |
| `TierModel`            | [`Mountain`][Mountain] ⛰️ | `model`, `textFile`, `file`                                  |
| `TierTasks`            | `Node`                    | `tasks`                                                      |
| `TierAuth`             | [`Mountain`][Mountain] ⛰️ | `auth`                                                       |
| `TierEncryption`       | [`Mountain`][Mountain] ⛰️ | `encryption`                                                 |
| `TierWebSocket`        | `Disabled`                | [`Mist`][Mist] 🌫️ WebSocket transport (gated off by default) |

**`Element/Wind/Source/Utility/Tier.ts`**

```ts
const Tier = {
	IPC: Pick("IPC", "Mountain"),
	Terminal: Pick("Terminal", "Mountain"),
	Tasks: Pick("Tasks", "Node"),
	Auth: Pick("Auth", "Node"),
	WebSocket: Pick("WebSocket", "Disabled"),
} as const;
```

> [!NOTE]
>
> The defaults in this snippet are the same ones tabulated above; the table is
> the contract and `Element/Wind/Source/Utility/Tier.ts` is where the defaults
> are applied.

The tier vocabulary is declared in `Element/Wind/Source/Utility/Tier.ts`,
generated by [`Maintain`][Maintain] 💪🏻 from
`Element/Maintain/CodegenTier/Source/Output/Tier.rs`. [`Cocoon`][Cocoon] 🦋
receives its tier defines through `CocoonTierDefine` at build time.

### Workbench Boot ⚡

**What the boot helpers do:** they install the host seam and `SkyBridge` before
the workbench starts.

`Element/Sky/Source/Workbench/Boot.ts` exports:

- `InstallWorkbenchHost()` imports [`Sky`][Sky] 🌌's route-selected bridge so
  `globalThis.__LAND_HOST__` is installed before the workbench boots.
- `WaitForTauriInvoke()` and `WaitForHostInvoke()` wait for the host invoke.
- `WaitForServices()` resolves when `globalThis.__CEL_SERVICES__` is set or a
  `cel:services-ready` / `cel:workbench-ready` event fires.
- `AdvanceWorkbenchLifecycle(Tag)` invokes `MountainIPCInvoke`
  `lifecycle:advancePhase` with phase 3 and, 1500 ms later, phase 4.
- `InstallWorkbenchSkyBridge(Tag)` installs every `sky://` listener once.

---

## Workbench Variants 🚀

**What a variant does:** it selects one shell (the workbench page, embedder and
route shape) and one build profile (the build configuration) at build time.

[**Land**][Land] 🏞️ resolves ten shell variants from
`Element/Sky/Source/Shell/RouteShell/Value/ShellTable.ts`, each mapped onto
[`Wind`][Wind] 🍃's single Route record and the R1-R43 catalog:

| Shell                     | Route                         | Shape / purpose                                   |
| ------------------------- | ----------------------------- | ------------------------------------------------- |
| `Browser`                 | R1 (serves R1/R15/R23/R40)    | Browser workbench                                 |
| `BrowserProxy`            | R8                            | Proxy-backed browser layout                       |
| `Electron`                | R7                            | Electron-compatible workbench                     |
| [`Mountain`][Mountain] ⛰️ | R3 (serves the R2-R43 family) | Tauri native workbench with the Electron layout   |
| `Mountain/WebviewHost`    | R35 (R35/R36/R37)             | Webview host shell                                |
| `Node`                    | R33 (R13/R33/R34)             | Node server shell                                 |
| `Bundled/Browser`         | R40                           | Prebuilt [`Rest`][Rest] ⛱️ bundle, browser pack   |
| `Bundled/Electron`        | R7                            | Prebuilt [`Rest`][Rest] ⛱️ bundle, electron pack  |
| `Bundled/Sessions`        | R40                           | Prebuilt [`Rest`][Rest] ⛱️ bundle, sessions pack  |
| `Bundled/Workbench`       | R30                           | Prebuilt [`Rest`][Rest] ⛱️ bundle, workbench pack |

`Maintain Build` selects one shell variant with `--Variant <name>` and one build
profile with `--Profile <name>`:

```sh
Element/Maintain/Target/release/Maintain Build --Variant Mountain
Element/Maintain/Target/release/Maintain Build --Profile debug-mountain
```

The build profiles include `debug`, `debug-electron`, `debug-mountain`,
`production`, `release`, `web-browser`, `bundler-preparation`, `oxc-bundle`,
`swc-bundle`, plus aliases and route profiles such as `debug-electron-bundled`
and `debug-headless`. A variant build resolves the default profile for the shell
when `--Profile` is omitted (`debug` for Browser/BrowserProxy/Node,
`debug-electron` for Electron, `debug-mountain` otherwise).

### Variant Selection Logic ⚙️

**What the selection logic does:** it selects the active shell from `Variant`,
`LandRoute`, or the mapped `Mountain`/`Electron`/`BrowserProxy` flags, then
derives the workbench layout, embedder and bundled pack from that shell's
[`Wind`][Wind] 🍃 route shape.

`Element/Sky/Source/pages/index.astro` imports `Active`, `BundleOn`,
`BundledVariantFor`, `EmbedderOf`, `PackList` and `WorkbenchTypeOf` from
`Element/Sky/Source/Shell/RouteShell`. `Active()` follows this order:

1. `Variant` (shell name or alias, e.g. `Mountain`, `Electron`, `BrowserProxy`)
2. `LandRoute` ([`Wind`][Wind] 🍃 route id `R30` or preset, resolved via
   `ResolveRoute`)
3. `Mountain=true`, `Electron=true`, `BrowserProxy=true`
4. default `Browser`

`Mountain` maps to the Electron layout (same workbench shape, different IPC
backend). `BrowserProxy` uses its own proxy-backed layout. Unused variants are
tree-shaken by Vite and do not enter the production module graph.

For bundled builds, `Boot` and `Pack` gate which variants are bundled through
Vite/Astro (see `Element/Sky/Source/Workbench/Bundled/<Variant>/Layout.astro`).

> [!NOTE]
>
> The four bundled layouts live under `Element/Sky/Source/Workbench/Bundled/` as
> `Browser`, `Electron`, `Sessions` and `Workbench`.

---

## Command Dispatch System 🎮

**What command dispatch does:** it takes one user gesture - a palette entry, a
keybinding or a programmatic call - and routes it to whichever of the three
layers actually owns that command.

[**Land**][Land] 🏞️ implements the VS Code command system across all three
layers:

### Command Registry Structure 💻

**What registration does:** it records, per layer, where a command's handler
lives, so dispatch has somewhere to look before it crosses a process boundary.

**`Command registration by layer`**

```text
Command Registration:
    Workbench (UI commands) -- registered in the WebView workbench
    Mountain (native)       -- registered as Tauri command handlers
    Cocoon (extensions)     -- registered via vscode.commands.registerCommand
```

> [!NOTE]
>
> Three registries, one namespace: a command id is unique across all three, and
> dispatch tries them in the order shown.

### Command Execution Flow 💻

**What the execution flow does:** it resolves a command locally when
[`Wind`][Wind] 🍃 owns it, and otherwise crosses into [`Mountain`][Mountain] ⛰️
and, if the handler is an extension's, on into [`Cocoon`][Cocoon] 🦋.

**`Command execution flow`**

```mermaid
sequenceDiagram
    participant User as User
    participant Wind as Wind CommandService
    participant Tauri as Tauri invoke
    participant Mountain as Mountain CommandHandler
    participant Cocoon as Cocoon CommandRouter

    User->>Wind: Trigger command (palette, keybinding, programmatic)
    Wind->>Wind: Is it a UI command?
    alt UI command
        Wind->>Wind: Execute directly in the workbench
    else Native or extension command
        Wind->>Tauri: MountainIPCInvoke { method: 'commands:execute' }
        Tauri->>Mountain: Route to CommandHandler
        Mountain->>Mountain: Is it a native command?
        alt Native command
            Mountain->>Mountain: Execute Rust handler
        else Extension command
            Mountain->>Cocoon: Vine.CocoonService/ProcessMountainRequest (reverse command route)
            Cocoon->>Cocoon: Execute extension command
            Cocoon-->>Mountain: GenericResponse
        end
        Mountain-->>Tauri: Result
        Tauri-->>Wind: Result
    end
    Wind-->>User: Command result
```

> [!NOTE]
>
> The fast path never leaves the WebView; only a native or extension command
> pays the `Tauri` and `gRPC` hops.

### Command Categories 💻

**What the categories do:** they say which layer registers each family of
commands, which is what determines the path a given command takes through the
flow above.

| Category        | Registered In             | Examples                                                                     |
| --------------- | ------------------------- | ---------------------------------------------------------------------------- |
| Native editor   | Workbench                 | `cursorMove`, `type`, `replacePreviousChar`                                  |
| Window/UI       | [`Mountain`][Mountain] ⛰️ | `workbench.action.toggleSidebar`, `workbench.action.terminal.toggleTerminal` |
| File operations | [`Mountain`][Mountain] ⛰️ | `workbench.action.files.save`, `workbench.action.files.openFile`             |
| Extension       | [`Cocoon`][Cocoon] 🦋     | `editor.action.formatDocument`, `git.commit`                                 |

---

## Editor Service Architecture ✏️

**What the editor service does:** it turns a URI into a live editor - resolving
a text model, filling it from [`Mountain`][Mountain] ⛰️, and mounting the
Monaco-based widget that renders it.

The editor service in [`Wind`][Wind] 🍃 integrates the VS Code CodeEditor widget
(based on Monaco) with `Tauri`'s WebView and [`Mountain`][Mountain] ⛰️'s native
capabilities:

### Text Model Management 📝

**What text model management does:** it resolves a URI to a text model, reads
the bytes through [`Mountain`][Mountain] ⛰️, and hands the populated model to a
newly instantiated editor widget.

**`Open-file path`**

```text
User opens file
    |
    v
Wind EditorService
    |
    +---> TextModelService resolves URI
    +---> IFileService.readFile() via Tauri -> Mountain
    +---> Content returned as Uint8Array
    +---> TextModel created with content
    +---> Language mode detected from file extension
    +---> Editor widget instantiated with TextModel
    |
    v
Editor renders in Sky UI
```

**[`Wind/Source/FileSystem/Implementation/FileSystemProviderImplementation.ts`][WindSourceFileSystemProviderImplementation]**

```ts
// The read step of the path above, crossing into Mountain's native fs.
const result = await invoke(MountainCommands.READ, path);
```

> [!NOTE]
>
> The provider is what makes `IFileService.readFile()` in the diagram resolve to
> a `Rust` syscall rather than a Node.js one.

### Editor Change Lifecycle 🔄

**What the change lifecycle does:** it propagates a keystroke from the widget
into the model's dirty state, and from there into the tab indicator, the save
pipeline and the autosave timer.

**`Dirty-state propagation`**

```text
User types in editor
    |
    v
CodeEditor widget fires onDidChangeTextContent
    |
    v
Wind TextModel marks model as dirty
    |
    v
Dirty state propagates to:
    +---> Tab indicator change (tab shows unsaved dot)
    +---> FileService save provider pipeline (see Workflow/SavingAFileWithSaveParticipants.md)
    +---> Autosave timer (if configured)
```

> [!NOTE]
>
> One flag fans out to three consumers; the save participant pipeline is the
> only one of them that can veto a write.

---

## VS Code API Coverage Strategy 🔬

**What the coverage strategy does:** it decides, per API, whether
[**Land**][Land] 🏞️ runs VS Code's own implementation unchanged or substitutes a
native `Rust` one - trading maximum compatibility against performance.

[**Land**][Land] 🏞️ uses a dual-track strategy for VS Code API coverage:

### Track A: Stock Node (Maximum Compatibility) 🧩

**What Track A does:** it runs VS Code's unmodified extension-host sources and
shims only the RPC glue beneath them, so behaviour matches upstream by
construction.

The [`Cocoon`][Cocoon] 🦋 extension host loads the vanilla VS Code
`extensionHostProcess.js` compiled by [`Rest`][Rest] ⛱️. `RPCProtocol` runs
in-process; `MainContext` methods are relayed to [`Mountain`][Mountain] ⛰️
through `Vine.CocoonService/ProcessMountainRequest`, and reverse calls dispatch
through `Element/Cocoon/Source/Protocol/Reverse.ts`.

Coverage: All APIs that the stock implementation handles in-process are
immediately compatible.

### Track B: Rust Native (Performance) ⚡

**What Track B does:** it intercepts the I/O-heavy calls and re-implements them
against [`Mountain`][Mountain] ⛰️'s native `Rust` services instead of Node.js.

For I/O-heavy APIs, [`Cocoon`][Cocoon] 🦋's `MainContext` `Relay` sends the
operation to [`Mountain`][Mountain] ⛰️ for native `Rust` execution, and
[`Mountain`][Mountain] ⛰️ dispatches the reverse route into the hosted ext-host
proxies. This provides:

- Faster filesystem operations (native syscalls vs Node.js fs)
- Direct OS integration (clipboard, dialogs, keychain)
- Native terminal PTY (`portable-pty` crate vs `node-pty`)
- Zero-copy buffer handling

On the [`Wind`][Wind] 🍃 side the equivalent interception point is
[`Wind/Source/Shim/IPCInterceptor.ts`][WindSourceShimIPCInterceptor], which is
gated behind `TierShim`.

**`Element/Wind/Source/Service/TauriMainProcessService/Dispatch/TauriMountainDispatch.ts`**

```ts
// Shim imports - every invoke is wrapped before it reaches Mountain.
import { createInterceptedInvoke } from "../../../Shim/IPCInterceptor.js";
```

> [!NOTE]
>
> With `TierShim=None` the wrapper is a pass-through and the module is
> tree-shaken out of the bundle entirely.

### Coverage Matrix 📊

**What the matrix does:** it records the verified state of each API surface, so
a contributor can tell a wired-but-unrendered feature from a working one.

The authoritative coverage matrix is at
[`Documentation/GitHub/VSCode-API-Coverage-Matrix.md`][VSCodeAPICoverageMatrixDoc].
Status symbols:

| Status        | Meaning                                               |
| ------------- | ----------------------------------------------------- |
| Working       | Activation + feature render path confirmed end-to-end |
| Partial       | RPC wired but UI render gap, or missing sub-method    |
| Stubbed       | Registration accepted but no effect                   |
| Not attempted | No implementation started                             |
| Lifted        | Pure-function stateless implementation already landed |

---

## Related Documentation 📋

**What this index does:** it points at the neighbouring documents that carry the
detail this chapter deliberately stops short of, with both the in-tree path and
its canonical URL.

| Document                                                                                                                                                 | Scope                                         |
| -------------------------------------------------------------------------------------------------------------------------------------------------------- | --------------------------------------------- |
| [Architecture][ArchitectureDoc] - [canonical][ArchitectureDoc]                                                                                           | System architecture overview                  |
| [BuildPipeline][BuildPipelineDoc] - [canonical][BuildPipelineDoc]                                                                                        | Build pipeline                                |
| [Polyfills][PolyfillsDoc] - [canonical][PolyfillsDoc]                                                                                                    | Compatibility shims and initialization layers |
| [RustInfrastructure][RustInfrastructureDoc] - [canonical][RustInfrastructureDoc]                                                                         | `Rust` backend components                     |
| [InterComponentProtocol][InterComponentProtocolDoc] - [canonical][InterComponentProtocolDoc]                                                             | `gRPC` protocol specification                 |
| [VSCode-API-Coverage-Matrix][VSCodeAPICoverageMatrixDoc] - [canonical][VSCodeAPICoverageMatrixDoc]                                                       | Comprehensive API status                      |
| [Workflow/ApplicationStartupAndHandshake][ApplicationStartupAndHandshakeDoc] - [canonical][ApplicationStartupAndHandshakeDoc]                            | Startup and handshake walkthrough             |
| [Workflow/CreatingAndInteractingWithAWebviewPanel][CreatingAndInteractingWithAWebviewPanelDoc] - [canonical][CreatingAndInteractingWithAWebviewPanelDoc] | Webview panel walkthrough                     |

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
[ApplicationStartupAndHandshakeDoc]:
	https://github.com/CodeEditorLand/Land/blob/Current/Documentation/GitHub/Workflow/ApplicationStartupAndHandshake.md
[ArchitectureDoc]:
	https://github.com/CodeEditorLand/Land/blob/Current/Documentation/GitHub/Architecture.md
[BuildPipelineDoc]:
	https://github.com/CodeEditorLand/Land/blob/Current/Documentation/GitHub/BuildPipeline.md
[CreatingAndInteractingWithAWebviewPanelDoc]:
	https://github.com/CodeEditorLand/Land/blob/Current/Documentation/GitHub/Workflow/CreatingAndInteractingWithAWebviewPanel.md
[InterComponentProtocolDoc]:
	https://github.com/CodeEditorLand/Land/blob/Current/Documentation/GitHub/InterComponentProtocol.md
[PolyfillsDoc]:
	https://github.com/CodeEditorLand/Land/blob/Current/Documentation/GitHub/Polyfills.md
[RustInfrastructureDoc]:
	https://github.com/CodeEditorLand/Land/blob/Current/Documentation/GitHub/RustInfrastructure.md
[VSCodeAPICoverageMatrixDoc]:
	https://github.com/CodeEditorLand/Land/blob/Current/Documentation/GitHub/VSCode-API-Coverage-Matrix.md
[WindSourceDoc]: https://github.com/CodeEditorLand/Wind/tree/Current/Source
[WindSourceFileSystemProviderImplementation]:
	https://github.com/CodeEditorLand/Wind/blob/Current/Source/FileSystem/Implementation/FileSystemProviderImplementation.ts
[WindSourcePreload]:
	https://github.com/CodeEditorLand/Wind/blob/Current/Source/Preload.ts
[WindSourceShimIPCInterceptor]:
	https://github.com/CodeEditorLand/Wind/blob/Current/Source/Shim/IPCInterceptor.ts
