# Land Documentation

This is the master index for the Land code editor's GitHub-facing documentation.
It catalogues the documents in `Documentation/GitHub/`, the workflow
walkthroughs, the telemetry module notes and the per-Element
`Documentation/GitHub/` trees.

Land comprises 17 Elements: `Air`, `Cache`, `Cocoon`, `Common`, `Echo`,
`Exchange`, `Grove`, `Maintain`, `Mist`, `Mountain`, `Rest`, `SideCar`, `Sky`,
`Vine`, `Water`, `Wind` and `Worker`. `Rest` owns the compiled VS Code tree.

- **Cocoon** is the default single-process `Node.js` host of the vanilla VS Code
  `extensionHostProcess.js` from `Rest` (`RPCProtocol` / `MainContext` /
  `ExtHostContext`). The `CocoonChild`, `WebWorker` and `Stdio` hosting variants
  remain available.
- **Grove** is the `Rust`/`WASM` extension host (`Wasmtime` sandbox) providing
  the `extension-host` capability; it is not a store.
- **Exchange** is the Element-agnostic export plane. It scans each Element's
  Composite assembly as source, projects
  `Composite::Vocabulary::Export::Export::Struct` records, resolves
  `Requires`/`Provides` and publishes the `Store::Interface::Export` family.
- **Wind** is the `Electron`→`Tauri` compatibility layer; it owns the route
  manifest in `Element/Wind/Source/Configuration/{Route,RouteCatalog}.ts`, which
  `Sky` consumes through `@codeeditorland/wind`, and the tracked shim in
  `Element/Wind/Source/Shim/`.
- **Sky** has 10 shells, one shared `CSP.ts` and a `SkyBridge` with 182 `sky://`
  channels in the generated `SkyChannels.ts`.
- **Water** emits Mountain's `Configuration/Generated/Water/` tree and the Vine
  and Cocoon `Configuration/Generated` trees; `SurfaceTree::Elements()` is empty
  at HEAD.
- **Maintain** owns the build, update and format CLI. Each Element keeps its own
  build/smoke scripts (`prepublishOnly.sh`, and `Run.sh` where present), and
  `Maintain Build` selects a `--Profile <name>` and a shell `--Variant <name>`.
- **Telemetry** is `OTLP`-only and dev opt-in. `.env.Land.Telemetry` sets
  `Emit=false`, `Capture=false`, `Trace=` (empty) and `Record=0`; `Record` gates
  Mountain's dev-log file sink, and release builds compile telemetry out.
- **Vine** gRPC is loopback + token + optional TLS.

```mermaid
graph TB
    Index["Documentation index"]
    Arch["Architecture"]
    Editor["EditorCore"]
    Proto["InterComponentProtocol"]
    Rust["RustInfrastructure"]
    Build["Building and BuildPipeline"]
    Flow["Workflow examples"]
    Elements["Per-Element Architecture docs"]

    Index --> Arch
    Index --> Editor
    Index --> Proto
    Index --> Rust
    Index --> Build
    Index --> Flow
    Index --> Elements
    Arch --> Editor
    Arch --> Proto
    Arch --> Rust
```

---

## Table of Contents 📑

1. [System Architecture](#system-architecture)
2. [Build System](#build-system)
3. [Workflow Examples](#workflow-examples)
4. [Module Notes](#module-notes)
5. [Per-Element Documentation](#per-element-documentation)
6. [Deep Dives](#deep-dives)
7. [Related Documentation](#related-documentation)
8. [Coverage Summary](#coverage-summary)
9. [Low-Level Shim and Coverage Telemetry](#low-level-shim-and-coverage-telemetry)

---

## System Architecture 🏗️

Documents covering the overall Land system, its components, and their
interactions.

| Document                                                         | Lines | Topics                                                                                                                                                                                                                                                                                                                                                                                                                                         |
| ---------------------------------------------------------------- | ----- | ---------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- |
| [`Architecture.md`](Architecture.md)                             | 710+  | Process model, component map, IPC architecture, service layers, data flow patterns                                                                                                                                                                                                                                                                                                                                                             |
| [`EditorCore.md`](EditorCore.md)                                 | 620+  | Workbench adaptation, Wind compatibility layer, service composition, command dispatch, workbench variants                                                                                                                                                                                                                                                                                                                                      |
| [`Polyfills.md`](Polyfills.md)                                   | 480+  | Preload shim, SkyBridge, Cocoon prelude, Rest pipeline, Worker service worker, LandFix diagnostics, OTLP telemetry bridge                                                                                                                                                                                                                                                                                                                      |
| [`RustInfrastructure.md`](RustInfrastructure.md)                 | 690+  | Substrate and Common contracts, Echo scheduler, Mountain internals, Mist DNS, Air daemon, Rest OXC, SideCar, Grove                                                                                                                                                                                                                                                                                                                             |
| [`InterComponentProtocol.md`](InterComponentProtocol.md)         | 770+  | Tauri IPC catalog, Vine gRPC proto definitions, MainContext relay, connection lifecycle, health monitoring                                                                                                                                                                                                                                                                                                                                     |
| [`RestSkyBundleProtocol.md`](RestSkyBundleProtocol.md)           | 500+  | Rest–Sky bundle protocol, manifests, asset rules and import rewriting                                                                                                                                                                                                                                                                                                                                                                          |
| [`Shim.md`](Shim.md)                                             | 320+  | Tracked Wind and Mountain shim modules, TierShim levels, decision matrix                                                                                                                                                                                                                                                                                                                                                                       |
| [`VSCode-API-Coverage-Matrix.md`](VSCode-API-Coverage-Matrix.md) | 580+  | Authoritative map of every top-level `vscode.*` API surface and its implementation split across Sky, Cocoon and Mountain; Track A vs Track B strategy; 105 tracked operations (55 Working, 6 Working with limits, 1 Working as always undefined, 43 Partial)                                                                                                                                                                                   |
| [`FilesystemFootprint.md`](FilesystemFootprint.md)               | 350+  | Index + ownership domains + bundle-identifier story. Six sub-documents: [`UserDotfile`](FilesystemFootprint/UserDotfile.md), [`PlatformPaths`](FilesystemFootprint/PlatformPaths.md) (macOS / Linux / Windows), [`PerElement`](FilesystemFootprint/PerElement.md), [`EnvironmentVariables`](FilesystemFootprint/EnvironmentVariables.md), [`Cleanup`](FilesystemFootprint/Cleanup.md), [`Encapsulation`](FilesystemFootprint/Encapsulation.md) |

---

## Build System 📦

Documents covering the build pipeline, environment configuration, and build
profiles.

| Document                                             | Lines | Topics                                                                                                                                        |
| ---------------------------------------------------- | ----- | --------------------------------------------------------------------------------------------------------------------------------------------- |
| [`Building.md`](Building.md)                         | 540+  | Prerequisites, Maintain Build flow, 48 profiles and 23 presets, shell variants, running the application, troubleshooting                      |
| [`BuildMatrix.md`](BuildMatrix.md)                   | 340+  | `.env.Land*` overlays, per-Element build systems, environment variable mapping                                                                |
| [`EnvironmentVariables.md`](EnvironmentVariables.md) | 780+  | Complete env var catalog, multi-file `.env.Land*` system, sourcing cascade, capability table                                                  |
| [`BuildPipeline.md`](BuildPipeline.md)               | 630+  | Build stages, env propagation to each Element, profile system, artifact layout, Rest compilation, Worker build, SideCar staging               |
| [`CLI.md`](CLI.md)                                   | 270+  | One parser tree, PascalCase verbs and flags, lowercase aliases, standard flag vocabulary, help and README tutorial shape, migration inventory |
| [`../Manual/README.md`](../Manual/README.md)         | —     | Generated manual: every profile, flavor, shell, preset and icon, with build and launch guidance                                                |

---

## Workflow Examples 📖

Detailed end-to-end walkthroughs of specific user interactions and system
operations.

| Document                                                                                                                   | Topics                                                                                                      |
| -------------------------------------------------------------------------------------------------------------------------- | ----------------------------------------------------------------------------------------------------------- |
| [`Workflow.md`](Workflow.md)                                                                                               | Workflow catalogue, process model and per-Element reference table                                           |
| [`Workflow/ApplicationStartupAndHandshake.md`](Workflow/ApplicationStartupAndHandshake.md)                                 | Mountain setup, Vine server, Cocoon spawn and Ready→InitData→Initialized handshake, Sky/Wind workbench load |
| [`Workflow/OpeningAFileFromTheUI.md`](Workflow/OpeningAFileFromTheUI.md)                                                   | File explorer click to Rest workbench editor, Wind filesystem provider and Mountain `file:read`             |
| [`Workflow/InvokingALanguageFeatureHoverProvider.md`](Workflow/InvokingALanguageFeatureHoverProvider.md)                   | Extension hover provider registration, Mountain Track/LanguageFeatureProvider dispatch and Sky UI           |
| [`Workflow/SavingAFileWithSaveParticipants.md`](Workflow/SavingAFileWithSaveParticipants.md)                               | Save interception with ExtHostSaveParticipant, workspace applyEdit and Mountain file write                  |
| [`Workflow/ExecutingACommandFromTheCommandPalette.md`](Workflow/ExecutingACommandFromTheCommandPalette.md)                 | Command registry, CommandProvider Native/Relay/Proxied dispatch                                             |
| [`Workflow/CreatingAndInteractingWithAWebviewPanel.md`](Workflow/CreatingAndInteractingWithAWebviewPanel.md)               | Extension webview panel lifecycle, serializer options and Sky InstallWebView                                |
| [`Workflow/CreatingAndInteractingWithAnIntegratedTerminal.md`](Workflow/CreatingAndInteractingWithAnIntegratedTerminal.md) | PTY process management, localPty routes and terminal bridge                                                 |
| [`Workflow/SourceControlManagementSCM.md`](Workflow/SourceControlManagementSCM.md)                                         | Built-in Git extension, Mountain native git surface and Sky SCM bridge                                      |
| [`Workflow/UserDataSynchronization.md`](Workflow/UserDataSynchronization.md)                                               | Current no-provider state, storage router, memento hydration and secret encryption                          |
| [`Workflow/RunningExtensionTests.md`](Workflow/RunningExtensionTests.md)                                                   | Testing API flow, TestProvider, Sky tests bridge and result publication                                     |
| [`Workflow/TierGatedImplementationSelection.md`](Workflow/TierGatedImplementationSelection.md)                             | Tier gating across Maintain, Wind, Cocoon, Mountain and Sky                                                 |

---

## Module Notes 🧩

| Document                                                                  | Lines | Purpose                                                     |
| ------------------------------------------------------------------------- | ----- | ----------------------------------------------------------- |
| [`Module/Telemetry/Overview.md`](../Module/Telemetry/Overview.md)         | 180+  | OTLP pipe, event names, configuration and bring-up sequence |
| [`Module/Telemetry/Effect-OTel.md`](../Module/Telemetry/Effect-OTel.md)   | 260+  | OpenTelemetry integration pattern across the tiers          |
| [`Module/Telemetry/Sidecars.md`](../Module/Telemetry/Sidecars.md)         | 250+  | Per-tier Rust sidecar telemetry wiring                      |
| [`Module/Telemetry/Tree-Shaking.md`](../Module/Telemetry/Tree-Shaking.md) | 220+  | Production-zero telemetry contract                          |

---

## Per-Element Documentation 🗺️

Each Land Element with a `Documentation/GitHub/` directory has a `README.md`, an
`Architecture.md` and a `DeepDive.md` there, covering its current shape,
internal module structure, data flow and implementation details.

### Rust Elements 🦀

| Element      | Role                                                                                                                  | Key Dependencies                                             | Doc                                                                                                               |
| ------------ | --------------------------------------------------------------------------------------------------------------------- | ------------------------------------------------------------ | ----------------------------------------------------------------------------------------------------------------- |
| **Common**   | Abstract core library: traits, Effect actions, DTOs and error types                                                   | `Substrate`, `tauri`, `serde`, `tokio`                       | [`Architecture.md`](https://github.com/CodeEditorLand/Common/tree/Current/Documentation/GitHub/Architecture.md)   |
| **Echo**     | Work-stealing task scheduler with priority tiers                                                                      | `Common`, `tokio`                                            | [`Architecture.md`](https://github.com/CodeEditorLand/Echo/tree/Current/Documentation/GitHub/Architecture.md)     |
| **Cache**    | Process-wide mmap and canonical-path caches                                                                           | `Common`                                                     | [`Architecture.md`](https://github.com/CodeEditorLand/Cache/tree/Current/Documentation/GitHub/Architecture.md)    |
| **Mountain** | Primary Tauri backend, gRPC host, sidecar orchestrator                                                                | `Common`, `Echo`, `Mist`                                     | [`Architecture.md`](https://github.com/CodeEditorLand/Mountain/tree/Current/Documentation/GitHub/Architecture.md) |
| **Air**      | Background daemon: updates, indexing and crypto                                                                       | `Common`, `Mist`                                             | [`Architecture.md`](https://github.com/CodeEditorLand/Air/tree/Current/Documentation/GitHub/Architecture.md)      |
| **Mist**     | Loopback `editor.land` DNS zone and WebSocket transport (library-only)                                                | `Common`                                                     | [`Architecture.md`](https://github.com/CodeEditorLand/Mist/tree/Current/Documentation/GitHub/Architecture.md)     |
| **Maintain** | Rust CLI for build, codegen and maintenance procedures                                                                | `Common`                                                     | [`Architecture.md`](https://github.com/CodeEditorLand/Maintain/tree/Current/Documentation/GitHub/Architecture.md) |
| **Grove**    | WASM extension host (`Wasmtime` sandbox)                                                                              | `Common`                                                     | [`Architecture.md`](https://github.com/CodeEditorLand/Grove/tree/Current/Documentation/GitHub/Architecture.md)    |
| **Rest**     | OXC-based TypeScript compiler and bundler                                                                             | `Common`                                                     | [`Architecture.md`](https://github.com/CodeEditorLand/Rest/tree/Current/Documentation/GitHub/Architecture.md)     |
| **SideCar**  | Vendored Node.js runtime manager (`Download`, `SideCar`, `SideCarServe`)                                              | `Common`                                                     | [`Architecture.md`](https://github.com/CodeEditorLand/SideCar/tree/Current/Documentation/GitHub/Architecture.md)  |
| **Exchange** | Element-agnostic export plane: scans assemblies, resolves `Requires`/`Provides`, publishes `Store::Interface::Export` | `Composite`, `Compositional`, `Hosted`, `Store`, `Syntactic` | [`README.md`](https://github.com/CodeEditorLand/Exchange/tree/Current/Documentation/GitHub/README.md)             |
| **Water**    | VS Code parity ledger and generator (probes -> Tiles -> exports)                                                      | `Core`, `Emit`, `Surface`                                    | [`README.md`](https://github.com/CodeEditorLand/Water/tree/Current/Documentation/GitHub/README.md)                |

### TypeScript Elements 📜

| Element    | Role                                                                     | Framework                   | Doc                                                                                                             |
| ---------- | ------------------------------------------------------------------------ | --------------------------- | --------------------------------------------------------------------------------------------------------------- |
| **Cocoon** | Default single-process Node.js host of vanilla `extensionHostProcess.js` | `Node.js`                   | [`Architecture.md`](https://github.com/CodeEditorLand/Cocoon/tree/Current/Documentation/GitHub/Architecture.md) |
| **Wind**   | Electron→Tauri compatibility layer; owns the route manifest and shim     | `Rest Compile` + TypeScript | [`Architecture.md`](https://github.com/CodeEditorLand/Wind/tree/Current/Documentation/GitHub/Architecture.md)   |
| **Sky**    | Astro UI component layer: 10 shells, shared CSP, SkyBridge 182 channels  | `Astro`                     | [`Architecture.md`](https://github.com/CodeEditorLand/Sky/tree/Current/Documentation/GitHub/Architecture.md)    |
| **Worker** | Service worker: caching and CSS interception                             | `Rest Compile`              | [`Architecture.md`](https://github.com/CodeEditorLand/Worker/tree/Current/Documentation/GitHub/Architecture.md) |

### Protocol Layer 🔌

| Element  | Role                                    | Format           | Doc                                                                                                           |
| -------- | --------------------------------------- | ---------------- | ------------------------------------------------------------------------------------------------------------- |
| **Vine** | gRPC protocol definitions and transport | Protocol Buffers | [`Architecture.md`](https://github.com/CodeEditorLand/Vine/tree/Current/Documentation/GitHub/Architecture.md) |

---

## Deep Dives 🔬

Most Elements also provide a `DeepDive.md` in their `Documentation/GitHub/`
directory with module-level detail and data shapes alongside `Architecture.md`.

| Element      | DeepDive                                                                                                  | Topics                                                                 |
| ------------ | --------------------------------------------------------------------------------------------------------- | ---------------------------------------------------------------------- |
| **Air**      | [`DeepDive.md`](https://github.com/CodeEditorLand/Air/tree/Current/Documentation/GitHub/DeepDive.md)      | Daemon architecture, gRPC server, update lifecycle, downloader         |
| **Cache**    | [`DeepDive.md`](https://github.com/CodeEditorLand/Cache/tree/Current/Documentation/GitHub/DeepDive.md)    | Cache keys, byte budgets, LRU eviction, failure paths                  |
| **Cocoon**   | [`DeepDive.md`](https://github.com/CodeEditorLand/Cocoon/tree/Current/Documentation/GitHub/DeepDive.md)   | Module map, MainContext relay, reverse dispatch, hosting and transport |
| **Common**   | [`DeepDive.md`](https://github.com/CodeEditorLand/Common/tree/Current/Documentation/GitHub/DeepDive.md)   | Effect system, Environment DI, trait architecture, service lifting     |
| **Echo**     | [`DeepDive.md`](https://github.com/CodeEditorLand/Echo/tree/Current/Documentation/GitHub/DeepDive.md)     | Queues, work stealing, priority scheduling, lifecycle                  |
| **Exchange** | [`DeepDive.md`](https://github.com/CodeEditorLand/Exchange/tree/Current/Documentation/GitHub/DeepDive.md) | Export plane modules, catalog and generation validation                |
| **Grove**    | [`DeepDive.md`](https://github.com/CodeEditorLand/Grove/tree/Current/Documentation/GitHub/DeepDive.md)    | WASM host layers, Wasmtime sandbox, transports                         |
| **Maintain** | [`DeepDive.md`](https://github.com/CodeEditorLand/Maintain/tree/Current/Documentation/GitHub/DeepDive.md) | Verb groups, build profiles, generator registry, gates                 |
| **Mist**     | [`DeepDive.md`](https://github.com/CodeEditorLand/Mist/tree/Current/Documentation/GitHub/DeepDive.md)     | Zone records, refusal boundary, WebSocket transport                    |
| **Mountain** | [`DeepDive.md`](https://github.com/CodeEditorLand/Mountain/tree/Current/Documentation/GitHub/DeepDive.md) | ApplicationRunTime, Track, state, Vine, process management             |
| **Rest**     | [`DeepDive.md`](https://github.com/CodeEditorLand/Rest/tree/Current/Documentation/GitHub/DeepDive.md)     | OXC pipeline, tree-build phases, bundle protocol                       |
| **SideCar**  | [`DeepDive.md`](https://github.com/CodeEditorLand/SideCar/tree/Current/Documentation/GitHub/DeepDive.md)  | Vendoring pipeline, binary resolution, serve precedence                |
| **Sky**      | [`DeepDive.md`](https://github.com/CodeEditorLand/Sky/tree/Current/Documentation/GitHub/DeepDive.md)      | Astro page architecture, workbench variants, SkyBridge installers      |
| **Vine**     | [`DeepDive.md`](https://github.com/CodeEditorLand/Vine/tree/Current/Documentation/GitHub/DeepDive.md)     | Proto definitions, gRPC services, code generation                      |
| **Water**    | [`DeepDive.md`](https://github.com/CodeEditorLand/Water/tree/Current/Documentation/GitHub/DeepDive.md)    | Fabric/Weave/Tile/Layer/Splash module reference                        |
| **Wind**     | [`DeepDive.md`](https://github.com/CodeEditorLand/Wind/tree/Current/Documentation/GitHub/DeepDive.md)     | Preload, channel routing, transport codecs, shim                       |
| **Worker**   | [`DeepDive.md`](https://github.com/CodeEditorLand/Worker/tree/Current/Documentation/GitHub/DeepDive.md)   | Caching, CSS interceptor, service worker lifecycle                     |

### Element-Specific Supplementary Docs 📎

Some Elements contain additional documentation beyond `DeepDive.md` and
`Architecture.md`:

| Element      | File                                                                                                                                          | Topics                                                                    |
| ------------ | --------------------------------------------------------------------------------------------------------------------------------------------- | ------------------------------------------------------------------------- |
| **Mountain** | [`NamingConventions.md`](https://github.com/CodeEditorLand/Mountain/tree/Current/Documentation/GitHub/NamingConventions.md)                   | PascalCase conventions, provider/DTO naming                               |
| **Echo**     | [`CONTRIBUTING.md`](https://github.com/CodeEditorLand/Echo/tree/Current/CONTRIBUTING.md)                                                      | Community contribution guide                                              |
| **Cocoon**   | [`CocoonImplementationPlan.md`](https://github.com/CodeEditorLand/Cocoon/tree/Current/Documentation/GitHub/CocoonImplementationPlan.md)       | Integration reference: hosting, handshake, Vine routes, MainContext relay |
| **Cocoon**   | [`CocoonImplementationSummary.md`](https://github.com/CodeEditorLand/Cocoon/tree/Current/Documentation/GitHub/CocoonImplementationSummary.md) | Subsystem map and current capabilities                                    |
| **Cocoon**   | [`RefactoringStrategy.md`](https://github.com/CodeEditorLand/Cocoon/tree/Current/Documentation/GitHub/RefactoringStrategy.md)                 | Source conventions, naming and module rules                               |
| **Cocoon**   | [`SourceRefactoringPlan.md`](https://github.com/CodeEditorLand/Cocoon/tree/Current/Documentation/GitHub/SourceRefactoringPlan.md)             | Source reference and subsystem responsibilities                           |
| **Cocoon**   | [`RefactoringBatchPlan.md`](https://github.com/CodeEditorLand/Cocoon/tree/Current/Documentation/GitHub/RefactoringBatchPlan.md)               | Batch/ownership map and change order                                      |
| **Cocoon**   | [`VsCodeValidationChecklist.md`](https://github.com/CodeEditorLand/Cocoon/tree/Current/Documentation/GitHub/VsCodeValidationChecklist.md)     | VS Code API compatibility validation                                      |

---

## Related Documentation 📖

- [`Documentation/INDEX.md`](../INDEX.md) - master index for the whole set
- [`Documentation/Module/Telemetry/`](../Module/Telemetry/) - Telemetry system
  docs (OTLP, integration pattern, sidecars, tree-shaking)
- `CHANGELOG.md` - Project changelog
- `CONTRIBUTING.md` - Contribution guidelines
- [`Building.md`](Building.md) - Build instructions and prerequisites
- [`Workflow.md`](Workflow.md) - Workflow document index

---

## Coverage Summary 📈

> [!NOTE] The current matrix tracks 105 `vscode.*` operations: **55 Working**,
> **6 Working (limits)**, **1 Working (always undefined)** and **43 Partial**.
>
> | Status                     | Operations |
> | -------------------------- | ---------- |
> | Working                    | 55         |
> | Working (limits)           | 6          |
> | Working (always undefined) | 1          |
> | Partial                    | 43         |
>
> Full per-namespace breakdown in
> [`VSCode-API-Coverage-Matrix.md`](VSCode-API-Coverage-Matrix.md).

---

## Low-Level Shim and Coverage Telemetry 🔵

Two interception tiers sit behind `TierShim`: engine-level interception and
application-service interception. The tracked shim modules live in
`Element/Wind/Source/Shim/` (`SwallowMap`, `RedirectBus`, `IPCInterceptor`,
`EventInterceptor`, `AsyncProxy`, `ServiceRedirects`, `QuickInputRedirect`,
`NetworkProxy`, `Gate`, `Type`) and
`Element/Mountain/Configuration/Source/Shim/` (`Gate`, `NativeBus`,
`SwallowMap`).

| `TierShim` | Meaning                                  |
| ---------- | ---------------------------------------- |
| `None`     | Off (default)                            |
| `Proxy`    | Audit-only service proxy                 |
| `Replace`  | Swap individual services with Land shims |
| `Own`      | Land owns the `InstantiationService`     |
| `Preempt`  | Land controls `BrowserMain.open()`       |

> [!NOTE] Gated behind the `TierShim` environment variable (default: `None`).
> See [Shim.md](Shim.md) and [EnvironmentVariables.md](EnvironmentVariables.md).

---

**Project Maintainers:** Source Open
([Source/Open@Editor.Land](mailto:Source/Open@Editor.Land)) |
[GitHub Repository](https://github.com/CodeEditorLand/Land) |
[Report an Issue](https://github.com/CodeEditorLand/Land/issues)
