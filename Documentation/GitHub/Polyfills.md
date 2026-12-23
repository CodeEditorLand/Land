# Polyfills and Compatibility Shims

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
>   (`LAND_EXTHOST_CHILD` is gone).
> - **Grove**: `Rust`/`WASM` extension host (`Wasmtime` sandbox) providing the
>   `extension-host` capability; not a store.
> - **Wind**: `Electron`→`Tauri` compatibility layer; dropped its generated
>   `SurfaceTable.ts` / `Module.ts` tree (`Sky` resolves its workbench surface
>   locally).
> - **Sky**: 10 shells, one shared `CSP.ts`, `SkyBridge` with 162 `sky://`
>   channels (excluded from CI for now).
> - **Water**: emits Mountain's `Configuration/Generated/Water/` tree and the
>   Vine and Cocoon `Configuration/Generated` trees; `SurfaceTree::Elements()`
>   is empty at HEAD.
> - **Maintain**: `Rust` CLI verbs; no `.sh` scripts except each Element's
>   `prepublishOnly.sh`.
> - **Telemetry**: `OTLP`-only, dev opt-in. `PostHog` is decommissioned - any
>   `PostHog*` variables or mentions below are historical and inert.
> - **Vine** gRPC: loopback + token + optional TLS. **Builds**: single-Variant,
>   `Maintain Build --Variant <name>`.

This document catalogues every polyfill, shim, and compatibility layer that
enables the `VS Code` workbench and extension host to function inside `Land`'s
`Tauri` WebView and `Node.js` sidecar architecture. These layers translate
`Electron` and `Node.js` APIs into their `Tauri` and `Rust` equivalents without
modifying upstream `VS Code` source code.

---

## Table of Contents 📑

1. [Wind Preload Shim](#wind-preload-shim)
2. [SkyBridge](#skybridge)
3. [Cocoon Initialization Prelude](#cocoon-initialization-prelude)
4. [Output Transform Pipeline](#output-transform-pipeline)
5. [Worker Service Worker](#worker-service-worker)
6. [LandFix Diagnostics](#landfix-diagnostics)
7. [Telemetry Bridge](#telemetry-bridge)
8. [Polyfill Lifecycle](#polyfill-lifecycle)
9. [Global Namespace Cleanup](#global-namespace-cleanup)
10. [Related Documentation](#related-documentation)

---

## Wind Preload Shim 🛡️

The Preload shim (`Wind/Source/Preload.ts`) establishes the `VS Code` workbench
execution environment inside the `Tauri` WebView. It runs as the first script
loaded by `index.html` and patches the global scope with `Electron`/`Node.js`
APIs before the workbench bundle loads.

### Execution Order 🚀

```mermaid
sequenceDiagram
    participant WebView as Tauri WebView
    participant Preload as Preload.ts
    participant Workbench as Workbench Bundle

    WebView->>Preload: Load index.html (inline script, synchronous)
    Preload->>Preload: Populate window.vscode
    Preload->>Preload: Configure window.MonacoEnvironment
    Preload->>Preload: Populate window.__CEL_LAND__.polyfills
    Preload-->>WebView: DispatchEvent land-preload-ready
    WebView->>Workbench: Load workbench bundle (async)
    Workbench->>Workbench: Read window.vscode.* for IPC and process info
```

### Shimming Strategy ⚙️

The `Preload` shim defines the following global replacements:

| VS Code Expectation         | Land Implementation                     | Mechanism                                                                      |
| --------------------------- | --------------------------------------- | ------------------------------------------------------------------------------ |
| `window.vscode.ipcRenderer` | `Tauri` `invoke()` wrapper              | Custom `IPCRenderer` interface in `Wind/Source/Types/Interface/IPCRenderer.ts` |
| `process.env`               | Object with tier-gated env vars         | Populated from `__LandTiers` at preload time                                   |
| `process.platform`          | `darwin` / `linux` / `win32`            | Derived from `navigator.userAgent` at preload time                             |
| `process.versions`          | Object with `node`, `http_parser`, `v8` | Populated from `navigator.userAgent`                                           |
| `process.argv`              | Array of launch arguments               | Received from `Tauri` `IPC`                                                    |
| `process.cwd()`             | Resolved workspace root                 | Set during init from `Mountain`                                                |
| `process.nextTick()`        | Custom microtask queue                  | Standard `queueMicrotask` + polyfill                                           |
| `globalThis.__filename`     | Environment path `appRoot`              | Path to workbench bundle root                                                  |
| `webFrame` (`Electron`)     | No-op stub                              | Methods return `undefined`                                                     |

### Diagnostic Tag 🔬

`Preload.ts` emits a `preload-shim` diagnostic entry:

```text
[preload-shim] window.vscode.ipcRenderer installed
[preload-shim] process shim installed
[preload-shim] land-preload-ready dispatched
```

This diagnostic is visible in `Mountain`'s `dev-log` when `Trace=preload-shim`
is set. It confirms the shim is active in the real `WebView` (not an `Astro`
`SSR` pass where `window` is a `Node.js` polyfill).

---

## SkyBridge 🌐

`SkyBridge` (`Sky/Source/Function/Sky/Bridge.ts`) is the runtime event routing
bridge between `Tauri`'s `IPC` system and the `VS Code` workbench's internal
message channel system. It is composed of focused sub-modules in the `Bridge/`
directory:

- `InstallCommands.ts` - `sky://command/*` handlers (execute, register,
  unregister)
- `InstallBootMarks.ts` - answers `sky://diagnostic/get-boot-marks` with the
  webview's `performance.mark` entries
- `InstallDebug.ts` - debug breakpoint gutter sync
  (`sky://debug/addBreakpoints`)
- `InstallDeadChannelListeners.ts` - Sky listeners for Mountain channels that
  previously had no handler (configuration reload, extension refresh, security
  notices, status bar, terminal pids, tree-view UI state, workspace trust,
  window maximize)
- `InstallDiagnostics.ts` - language diagnostics relay to `Monaco`
- `InstallEditorAndOutput.ts` - `sky://workspace/applyEdit`, `save`, `saveAll`,
  `saveAs`, and output-channel channels (`create`, `append`, `clear`, `replace`,
  `show`, `hide`, `dispose`)
- `InstallEditorOperations.ts` - `Monaco` content debounce (300 ms) ->
  `sky:model:contentChanged` -> `$acceptModelChanged` -> `Cocoon`
  `onDidChangeTextDocument`
- `InstallFanOut.ts` - fan-out dispatcher for multi-subscriber channels
- `InstallInlineCompletions.ts` -
  `ILanguageFeaturesService.inlineCompletionsProvider.register()` relay
- `InstallLanguageFeatures.ts` - wildcard Monaco language-feature providers
  forwarding `language:provide*` / `language:prepare*` channels (including the
  six newer formatting, color-presentation, multi-document-highlight, drop-edit,
  prepare-paste and paste-edit channels)
- `InstallProgressTerminalWorkspace.ts` - progress notifications and terminal
  events
- `InstallScm.ts` - `SCM` provider registration with 10 x 200 ms retry for
  `__CEL_SERVICES__.SCM` population race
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

| Tauri Event                     | VS Code Workbench Channel   | Direction                 |
| ------------------------------- | --------------------------- | ------------------------- |
| `mountain:configurationChanged` | `onDidChangeConfiguration`  | `Mountain` -> `Workbench` |
| `mountain:extensionsChanged`    | `onDidChangeExtensions`     | `Mountain` -> `Workbench` |
| `mountain:themeChanged`         | `onDidChangeColorTheme`     | `Mountain` -> `Workbench` |
| `mountain:fileChanged`          | `FileSystem` watcher events | `Mountain` -> `Workbench` |
| `cocoon:commandExecuted`        | Extension command result    | `Cocoon` -> `Workbench`   |

### Bridge Architecture 🏗️

```mermaid
graph LR
    Mountain[Mountain Rust] -->|Tauri event| Listener[Tauri WebView event listener]
    Listener --> SkyBridge[SkyBridge]
    SkyBridge -->|Translate to VS Code channel format| Handler[Workbench handlers]
    Handler --> Service[VS Code Workbench service]
    Service -->|onDidChange event fires| Callback[Callback registered by workbench]

    Mountain -.->|mountain:configurationChanged| SkyBridge
    Mountain -.->|mountain:extensionsChanged| SkyBridge
    Mountain -.->|mountain:themeChanged| SkyBridge
    Mountain -.->|mountain:fileChanged| SkyBridge
    Cocoon -.->|cocoon:commandExecuted| SkyBridge
```

### HTML Injection and Webview Input 🔌

`SkyBridge` manages the lifecycle of webview content injection through
`first-set-html` logging. When an extension creates a webview panel, the flow
is:

```mermaid
flowchart TD
    EXT[Extension calls vscode.window.createWebviewPanel()] --> COCOON[Cocoon sends gRPC createWebviewPanel request]
    COCOON --> MOUNTAIN[Mountain creates Wry webview]
    MOUNTAIN --> SKY[Sky webview sets HTML content]
    SKY --> M[SkyBridge logs: first-set-html applied=method]
    SKY --> S[SkyBridge logs: first-set-html applied=setter]
    SKY --> K[SkyBridge logs: first-set-html applied=skipped]
    M --> MNOTE[content reached real WebviewInput]
    S --> SNOTE[content stored, view not yet parked]
    K --> KNOTE[no parked view available - silent drop]
```

---

## Cocoon Initialization Prelude 🚀

The `Cocoon` initialization prelude (`Cocoon/Source/Effect/Bootstrap.ts`) runs
before any extension code executes. It establishes the execution environment for
the `VS Code` `Extension Host` within `Node.js`.

### Prelude Sequence 🚀

```text
Cocoon Node.js process starts
    |
    v
Stage 1: Environment
    - Records Node.js version, platform, arch
    |
    v
Stage 2: Configuration
    - Resolves MOUNTAIN_GRPC_PORT (default 50051) and COCOON_GRPC_PORT (default 50052)
    - Populates globalThis.__cocoonBootstrapConfig
    - Populates globalThis.__LandTiers from esbuild __LandTier_<Capability>__ defines,
      falling through to process.env.Tier<Capability> and hard-coded defaults
    |
    v
Stage 3: RPCServer  <- must bind BEFORE MountainConnection
    - Starts Cocoon's gRPC server on COCOON_GRPC_PORT (default 50052)
    - Mountain's 30-second gRPC connection budget begins ticking from spawn;
      RPCServer must be listening before that budget expires
    |
    v
Stage 4: ModuleInterceptor
    - Initializes and installs the Node.js require() interceptor
    - Remaps electron -> Tauri stubs, patches VS Code bundle loading
    |
    v
Stage 5: MountainConnection
    - TCP-probes Mountain on port 50051 (up to 3 attempts, 100 ms -> 500 ms backoff)
    - Opens gRPC channel; retries up to 5 times with exponential back-off
    - On success emits $initialHandshake; waits for initExtensionHost payload
    |
    v
Stage 6: Extensions
    - Fetches all extensions; activates enabled ones concurrently (up to 8 in parallel)
    - Activation uses topological ordering: if extension A declares
      extensionDependencies: ["B"], B is activated first. An InProgress Set
      prevents circular dependency deadlocks.
    |
    v
Stage 7: HealthCheck (skippable via skipHealthCheck option)
    - Runs checkAllServices(); marks overall result healthy/degraded/unhealthy
    |
    v
Extension host ready for use
```

Note: `MOUNTAIN_GRPC_PORT` and `COCOON_GRPC_PORT` are read in
`Element/Cocoon/Source/Service/Effect/Bootstrap.ts` and are documented in
[EnvironmentVariables](EnvironmentVariables.md).

### RequireInterceptor 🧩

The `RequireInterceptor` patches `Node.js`'s `require()` to:

1. Remap `electron` module references to local shims (empty objects with
   expected method shapes)
2. Remap `original-fs` to `fs` (`Node.js` standard library)
3. Intercept `VS Code` module loading to inject `Land`-specific patches
4. Provide shims for native modules (`keytar`, `spdlog`,
   `vscode-windows-registry`)

The interceptor is installed before any `VS Code` source code is loaded,
ensuring module resolution works correctly for the unmodified `extHost*.ts`
sources.

---

## Rest Transform Pipeline 🔧

`Rest` (through its `Rewrite`, `Substitute`, `Patch` and `Configure` passes, and
the `Server/Polyfill.rs` shell polyfill table) applies the transforms during the
compilation of `VS Code` platform code; there is no `Output` Element - `Rest`
owns the compiled tree and the build entry hands work to `Rest Server`:

`Rewrite` now owns the concrete polyfill contracts: `FileProtocol` routes to
Mountain's `extensions:get` / `file:read`; `IPCRenderer` installs real Tauri
listeners with event mapping; `Process` forwards nativeHost commands; `Search`
clears its cache; `Webview` emits host-aware `BlobScript` and CSP;
`CELExposeAccessor` exposes `OutputChannelRegistry` and `Decorations` plus
aliases; and `ModuleBootstrap` installs the MessagePort pair. `Substitute`
places the real provider modules (4 realised contracts across 3 providers:
telemetry, both update variants and extension gallery) and runs in the live
watch `Pipeline`; `Server`'s rewritten output includes `ExtHostShim.Written`.

### Transform Categories 📊

| Transform               | Purpose                                                               | Applied By                   |
| ----------------------- | --------------------------------------------------------------------- | ---------------------------- |
| Module resolution remap | Replace `electron` imports with `Tauri` stubs                         | `ESBuild` `alias` config     |
| `define` substitution   | Replace `process.platform` checks with compile-time constants         | `ESBuild` `define` config    |
| CSS import interception | Wrap CSS imports for runtime `<link>` injection                       | `ESBuild` plugin             |
| Source map chaining     | Preserve original `VS Code` source maps through transforms            | `ESBuild` `sourcemap` config |
| Dead code elimination   | Remove `Electron`-specific code paths (window management, tray, etc.) | `ESBuild` tree shaking       |

### Platform Code Markers ⚙️

`Rest` identifies platform-specific code sections through marker comments:

```typescript
// @CEL:platform:electron-start
// This block runs on Electron workbench variant
// @CEL:platform:electron-end

// @CEL:platform:mountain-start
// This block runs on Mountain workbench variant
// @CEL:platform:mountain-end
```

These markers are respected by the `VS Code` platform code and used by the
`Workbench` variant selection system.

### Cocoon `console.*` Replacement 🧩

In production `Cocoon` source, all `console.log`, `console.warn`, and
`console.error` calls are replaced with `CocoonDevLog` (routes through
`Mountain`'s `dev-log` sink) or `process.stdout.write` / `process.stderr.write`
directly. This ensures diagnostic output survives `esbuild`'s
`drop: ["console"]` pass, which strips bare `console.*` calls from production
bundles.

### Sky Sourcemap Strategy 📦

`Sky` dev builds use `sourcemap: "inline"` so the browser profiler and
`DevTools` can resolve minified symbols back to original `TypeScript` source
without a separate `.map` file download. Production builds use the standard
external sourcemap (a `.js.map` file alongside the bundle).

---

## Worker Service Worker 🗂️

The `Worker` element provides a `service worker` that enables offline support
and optimizes asset loading:

### Caching Strategy ⚙️

| Request Type                       | Strategy        | Cache Name           | Duration |
| ---------------------------------- | --------------- | -------------------- | -------- |
| Navigation (`HTML`)                | `Network-first` | `land-pages-v1`      | Session  |
| Static assets (`JS`, `CSS`, fonts) | `Cache-first`   | `land-static-v1`     | 7 days   |
| Extension assets                   | `Cache-first`   | `land-extensions-v1` | 24 hours |
| External resources                 | `Network-only`  | None                 | N/A      |

### Dynamic CSS Interception 🔌

A unique feature of the `Worker` is its dynamic `CSS` loading interceptor:

```mermaid
flowchart TD
    A[JavaScript imports CSS file] --> B[Service Worker intercepts import]
    B --> C[Checks if request is JS -> CSS import]
    B --> D[Returns a JS module that:]
    D --> D1[1. Creates a &lt;link rel=&quot;stylesheet&quot;&gt; element]
    D --> D2[2. Sets href to the original CSS URL cached]
    D --> D3[3. Appends to document.head]
    D --> D4[4. Returns a Promise that resolves on load]
    C --> E[CSS loads via native browser mechanism]
    D --> E
```

This enables the `VS Code` `Workbench` and extensions to `import 'styles.css'`
in `JavaScript` modules while leveraging the browser's native `CSS` loading for
proper cascade ordering.

### Service Worker Lifecycle 🚀

```mermaid
sequenceDiagram
    participant Sky as Sky
    participant Worker as Worker

    Sky->>Worker: Register on application start
    Worker->>Worker: Install, caching critical assets (install event)
    Sky->>Worker: Signal activation via message channel (activate event)
    Worker->>Worker: Begin intercepting fetch events
    Worker->>Worker: Listen for update messages from Sky
    Worker->>Worker: On update, skip waiting and reload clients
```

---

## LandFix Diagnostics 🔬

The `@landfix` system provides structured diagnostic logging across all
processes:

### Diagnostic Tag System 🏷️

| Tag                | Source              | Purpose                               |
| ------------------ | ------------------- | ------------------------------------- |
| `preload-shim`     | `Wind` `Preload.ts` | Confirms shim installation success    |
| `landfix:layer`    | `Wind` `Layer`      | Service layer composition diagnostics |
| `landfix:tier`     | All processes       | Runtime tier banner                   |
| `landfix:bridge`   | `SkyBridge`         | Event bridge state changes            |
| `landfix:cocoon`   | `Cocoon`            | Extension host lifecycle              |
| `landfix:mountain` | `Mountain`          | Backend service initialization        |

### Runtime Tier Banner 📈

Every process emits a tier banner at startup showing the resolved tier values:

```text
[LandFix:Tier] TierFileSystem=Layer4 TierGlob=Native TierRemoteProcedureCall=gRPC
[LandFix:Tier] TierConfiguration=Layer3 TierFileWatcher=Layer4 TierClipboard=Layer3
[LandFix:Tier] TierExtensionActivation=Layer3 TierExtensionScan=Layer3 TierModuleCache=Layer2
```

The three banners (`Mountain`, `Cocoon`, `Wind`) must agree. A mismatch
indicates env propagation drift.

### Dev-Log File Sink 🗃️

`Mountain` writes diagnostic output to a structured `dev-log` file when
`Trace=all` and `Record=1` are set:

```text
<app_data_dir>/<bundle>/logs/<timestamp>/Mountain.dev.log
```

The `dev-log` captures:

- Process lifecycle events (spawn, crash, exit)
- Service initialization sequence
- `gRPC` connection state changes
- Diagnostic tags from all processes
- Unhandled errors with stack traces

---

## Telemetry Bridge 📊

`Land` telemetry is `OTLP`-only and a development opt-in. `PostHog` is
decommissioned: no `posthog` client ships and the `PostHogBridge.ts` path is
historical.

```mermaid
flowchart TD
    Emit[Wind service emits telemetry event] --> Check{Telemetry opt-in flag}
    Check -->|OTLP enabled| OTLP[Sends to OTLP collector via gRPC]
    Check -->|disabled| Drop[Silently drops event]
```

### Mountain Telemetry 📈

`Mountain`'s telemetry layer sends events from `Rust` directly to the `OTLP`
collector (via the `opentelemetry` crate).

### Telemetry Kill Switch ⚙️

Setting `Disable=true` in any `.env.Land*` file disables all telemetry and
polyfill injection globally. This is read at build time and burned into the
binary, with no runtime toggle.

---

## Polyfill Lifecycle 🔄

The startup sequence coordinates all polyfill layers:

```mermaid
sequenceDiagram
    participant WebView as Tauri WebView
    participant Worker as Service Worker
    participant Preload as Preload.ts
    participant Bridge as SkyBridge
    participant Bundle as Workbench Bundle
    participant Wind as Wind Services
    participant User as System Ready

    WebView->>Worker: Register service worker
    Worker->>Worker: Install and activate
    Worker->>Worker: Begin intercepting fetch

    WebView->>Preload: Execute Preload.ts
    Preload->>Preload: Install window.vscode shim
    Preload->>Preload: Install process shim
    Preload-->>WebView: Dispatch land-preload-ready

    WebView->>Bridge: Initialize SkyBridge
    Bridge->>Bridge: Register Tauri event listeners
    Bridge->>Bridge: Populate event translation tables

    WebView->>Bundle: Load workbench bundle
    Bundle->>Bundle: Resolve modules via RequireInterceptor
    Bundle->>Wind: Call Workbench.startup()
    Wind->>Wind: Compose Layer stack
    Wind->>Wind: Connect to Mountain via Tauri invoke
    Wind-->>User: Ready for user interaction
```

### Polyfill Disable Flag ⚙️

The `Disable` environment variable is the verified master kill switch. Only two
values are recognized:

- `Disable=true` - All polyfills and telemetry injection skipped
- `Disable=false` (default) - Normal polyfill installation

`Disable=true` is the value used in `.env.Land.Sample` and
`.env.Land.Diagnostics.Sample`. Selective per-layer bypass is not implemented.

---

## Global Namespace Cleanup 🧹

After all shims are installed and the `Workbench` is loaded, the `Preload` shim
removes temporary globals to avoid polluting the `Workbench` global namespace:

```typescript
// After shim installation
delete (window as any).__land_preload_tmp;
delete (window as any).__land_polyfill_cache;
```

Only essential globals remain on `window.vscode` and `globalThis.__LandTiers`.

---

## Related Documentation 📋

- [Architecture](Architecture.md) - System architecture
- [EditorCore](EditorCore.md) - `Wind` service layer and workbench adaptation
- [BuildPipeline](BuildPipeline.md) - Build pipeline
- [RustInfrastructure](RustInfrastructure.md) - `Rust` backend components
- [InterComponentProtocol](InterComponentProtocol.md) - `gRPC` protocol
- [EnvironmentVariables](EnvironmentVariables.md) - Environment variable
  definitions
- [VSCode-API-Coverage-Matrix](VSCode-API-Coverage-Matrix.md) - API support
  status
- [Workflow/CreatingAndInteractingWithAWebviewPanel](Workflow/CreatingAndInteractingWithAWebviewPanel.md)

---

**Project Maintainers:** Source Open
([Source/Open@Editor.Land](mailto:Source/Open@Editor.Land)) |
[GitHub Repository](https://github.com/CodeEditorLand/Land) |
[Report an Issue](https://github.com/CodeEditorLand/Land/issues)
