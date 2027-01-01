# Land Project Architecture

A high-level overview of the architecture and the core workflows that drive the
application. It introduces the 17 Elements, their process boundaries and
communication channels, then indexes every workflow walkthrough and the
system-level documents that complement them.

[**Land**][Land] 🏞️ is composed of 17 Elements: [`Air`][Air] 🪁,
[`Cache`][Cache] 📦, [`Cocoon`][Cocoon] 🦋, [`Common`][Common] 🧑🏻‍🏭,
[`Echo`][Echo] 📣, [`Exchange`][Exchange] 🔁, [`Grove`][Grove] 🌳,
[`Maintain`][Maintain] 💪🏻, [`Mist`][Mist] 🌫️, [`Mountain`][Mountain] ⛰️,
[`Rest`][Rest] ⛱️, [`SideCar`][SideCar] 🚃, [`Sky`][Sky] 🌌, [`Vine`][Vine] 🌿,
[`Water`][Water] 💧, [`Wind`][Wind] 🍃, and [`Worker`][Worker] 🍩.
[`Rest`][Rest] ⛱️ owns the compiled VS Code tree (the workbench bundle and
`extensionHostProcess.js`); [`Exchange`][Exchange] 🔁 is the Element-agnostic
export plane; [`Grove`][Grove] 🌳 is the Rust/WASM extension host;
[`Water`][Water] 💧 is a retired research archive excluded from the root Cargo
workspace; [`Maintain`][Maintain] 💪🏻 owns generated trees and builds.

The system is composed of these primary components:

- [**`Common`**][Common] 🧑🏻‍🏭 (Rust crate):
    - The abstract core library.
    - Defines the architectural language of the application.
    - Defines traits, data structures, and DTOs.
    - Defines a declarative effect system.
    - Has no knowledge of the final implementation.
- [**`Mountain`**][Mountain] ⛰️ (Rust application):
    - The native backend.
    - A Tauri application.
    - Implements the abstract traits from [`Common`][Common] 🧑🏻‍🏭.
    - Manages the native OS interactions.
    - Runs the [`Vine`][Vine] 🌿 gRPC server.
    - Owns native filesystem access.
    - Spawns and supervises the [`Cocoon`][Cocoon] 🦋 and [`Air`][Air] 🪁
      sidecars.
    - Dispatches commands and extension-host calls through its `Track`
      dispatcher.
- [**`Rest`**][Rest] ⛱️ (Rust compiler):
    - Compiles the VS Code TypeScript tree with OXC.
    - Owns the compiled workbench and `extensionHostProcess.js` output.
    - Rewrites and polyfills the workbench (`FileProtocol`, `IPCRenderer`,
      `Process`, and related shims).
- [**`Wind`**][Wind] 🍃 (TypeScript compatibility layer):
    - The `Electron` → `Tauri` compatibility layer.
    - Owns the route manifest in `Element/Wind/Source/Configuration/Route.ts`
      and `Element/Wind/Source/Configuration/RouteCatalog.ts`, consumed by
      [`Sky`][Sky] 🌌 through `@codeeditorland/wind`.
    - Provides the `window.vscode` preload shim and the Tauri-backed filesystem
      provider.
- [**`Sky`**][Sky] 🌌 (TypeScript UI):
    - The Astro-based UI layer with 10 shells and one shared `CSP.ts`.
    - Renders the workbench loaded from [`Rest`][Rest] ⛱️.
    - Bridges Tauri events, commands, and `sky://` channels to the workbench
      through `SkyBridge` (185 unique `sky://` channel entries in the generated
      `SkyChannels.ts`).
- [**`Cocoon`**][Cocoon] 🦋 (TypeScript application):
    - The default single-process `Node.js` host of the vanilla VS Code
      `extensionHostProcess.js` from [`Rest`][Rest] ⛱️ (`CocoonInProcess`).
    - The `CocoonChild` (`LAND_EXTHOST_CHILD=1`), `WebWorker`, and `Stdio`
      hosting variants remain available.
    - Hosts the vanilla extension host over `RPCProtocol` / `MainContext` /
      `ExtHostContext`.
    - Relays `MainContext` calls to [`Mountain`][Mountain] ⛰️ over
      [`Vine`][Vine] 🌿 gRPC; reverse calls from [`Mountain`][Mountain] ⛰️ and
      [`Sky`][Sky] 🌌 dispatch through `Protocol/Reverse.ts`.
    - Reads its initialization payload from `LAND_INIT_DATA_FILE` when
      [`Mountain`][Mountain] ⛰️ supplies it.
- [**`Grove`**][Grove] 🌳 (Rust/WASM):
    - The Rust/WASM extension host running extensions in a `Wasmtime` sandbox.
    - Provides the `extension-host` capability; it is not a store.
- [**`Exchange`**][Exchange] 🔁 (Rust):
    - The Element-agnostic export plane.
    - Scans each Element's Composite assembly as source, projects
      `Composite::Vocabulary::Export::Export::ExportExport` records, resolves
      `Requires`/`Provides`, and publishes the `Store::Interface::Export`
      family.
- [**`Water`**][Water] 💧 (Rust, research archive):
    - Retired `VS Code` parity research archive excluded from the root `Cargo`
      workspace; no generation or build role.
- [**`Maintain`**][Maintain] 💪🏻 (Rust CLI):
    - Owns the build, update, and format CLI and generated trees:
      `Codegen Protocol`, `Codegen Surface` and `Codegen LanguageFeatureSurface`
      emit [`Mountain`][Mountain] ⛰️'s `Configuration/Generated/Surface/` tree
      and [`Vine`][Vine] 🌿's `Configuration/Generated/` tree; `Codegen Reverse`
      and `Codegen MainThreadProtocol` emit [`Cocoon`][Cocoon] 🦋's
      `Source/Protocol/Generated/` tree.
    - Builds with `Maintain Build --Profile <name>` (profiles such as `debug`,
      `debug-electron`, `production`, `release`, and the route profiles) and
      selects one shell variant with `--Variant <name>`.
    - Each Element keeps its own build and smoke scripts (`prepublishOnly.sh`,
      and `Run.sh` where present).
- [**`Vine`**][Vine] 🌿 (Protocol):
    - The gRPC protocol definitions and transport.
    - Runs on loopback with a session token and optional TLS.
- [**`Echo`**][Echo] 📣, [**`Mist`**][Mist] 🌫️, [**`Air`**][Air] 🪁,
  [**`Cache`**][Cache] 📦, [**`SideCar`**][SideCar] 🚃,
  [**`Worker`**][Worker] 🍩:
    - [`Echo`][Echo] 📣: work-stealing scheduler.
    - [`Mist`][Mist] 🌫️: DNS isolation server.
    - [`Air`][Air] 🪁: background daemon.
    - [`Cache`][Cache] 📦: process-wide mmap and canonical-path caches.
    - [`SideCar`][SideCar] 🚃: vendored runtime manager.
    - [`Worker`][Worker] 🍩: service worker.

Communication between components:

- [`Mountain`][Mountain] ⛰️ and [`Cocoon`][Cocoon] 🦋 communicate through
  [`Vine`][Vine] 🌿 gRPC on loopback with a session token and optional TLS.
  [`Cocoon`][Cocoon] 🦋 relays `MainContext` calls to
  [`Mountain`][Mountain] ⛰️'s `Vine.CocoonService/ProcessMountainRequest`, and
  [`Mountain`][Mountain] ⛰️ sends reverse requests to [`Cocoon`][Cocoon] 🦋's
  `Vine.CocoonService` service.
- [`Mountain`][Mountain] ⛰️ and the [`Wind`][Wind] 🍃/[`Sky`][Sky] 🌌 renderer
  communicate through Tauri events, Tauri commands, `MountainIPCInvoke`, and
  `sky://` channels.
- [`Sky`][Sky] 🌌 renders the workbench owned by [`Rest`][Rest] ⛱️; the
  workbench's main-thread calls reach [`Cocoon`][Cocoon] 🦋's extension host
  through [`Mountain`][Mountain] ⛰️'s relay and [`Cocoon`][Cocoon] 🦋's
  `Protocol/Reverse.ts` dispatcher.
- Telemetry is OTLP-only and opt-in for development. [`Mountain`][Mountain] ⛰️,
  [`Cocoon`][Cocoon] 🦋, and the renderer emit spans with Unix-epoch nanosecond
  timestamps. `.env.Land.Telemetry` carries `Pipe` (default
  `http://127.0.0.1:4318`), `Emit`, `Capture`, `Trace`, and `Record`; the
  overlay sets `Emit=false`, `Capture=false`, `Trace=` (empty), and `Record=0`,
  while provider and [`Cocoon`][Cocoon] 🦋 fallbacks are `true`/`true`/`all` and
  [`Common`][Common] 🧑🏻‍🏭's runtime loader falls back to `false`/`false`. `Record`
  gates [`Mountain`][Mountain] ⛰️'s dev-log file sink.

---

## Table of Contents 📑

1. [Process Model](#process-model)
2. [Core Workflows](#core-workflows)
3. [System Documentation](#system-documentation)
4. [Per-Element Architecture](#per-element-architecture)
5. [Related Documentation](#related-documentation)

---

## Process Model 🗺️

```mermaid
graph TB
    User["User"]
    UI["Sky + Wind<br/>TypeScript UI renderer"]
    Rest["Rest<br/>compiled VS Code workbench"]
    Mtn["Mountain<br/>Rust native backend"]
    Coc["Cocoon<br/>Node.js extension host"]
    Cmn["Common<br/>Rust abstract core"]
    Maintain["Maintain<br/>generation and build"]

    User --> UI
    UI -->|renders| Rest
    UI -->|Tauri events and commands| Mtn
    Mtn -->|Vine gRPC, loopback + token| Coc
    Coc -->|Vine gRPC, loopback + token| Mtn
    Mtn -->|implements traits| Cmn
    Maintain -.->|generates configuration| Mtn
    Maintain -.->|generates configuration| Coc
```

---

## Core Workflows 🔄

Each workflow below is a step-by-step guide: what the user or extension does,
which Element handles each hop, and where the implementation and verification
live.

| #   | Workflow                                                                                                       | Elements                                                                                                        | Description                                                                                                                                                                                                                                                      |
| --- | -------------------------------------------------------------------------------------------------------------- | --------------------------------------------------------------------------------------------------------------- | ---------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- |
| 1   | [Application Startup and Handshake][WorkflowApplicationStartupAndHandshake]                                    | [`Mountain`][Mountain] ⛰️, [`Cocoon`][Cocoon] 🦋, [`Rest`][Rest] ⛱️, [`Wind`][Wind] 🍃, [`Sky`][Sky] 🌌         | Describes the complete end-to-end process of launching [`Mountain`][Mountain], spawning [`Cocoon`][Cocoon], handshaking with the default in-process vanilla extension host, and establishing a stable, initialized state for both the UI and the extension host. |
| 2   | [Opening a File from the UI][WorkflowOpeningAFileFromTheUI]                                                    | [`Rest`][Rest] ⛱️, [`Wind`][Wind] 🍃, [`Sky`][Sky] 🌌, [`Mountain`][Mountain] ⛰️                                | Details the flow from a user clicking a file in the workbench Explorer to the content being read from disk by [`Mountain`][Mountain] and rendered in the editor.                                                                                                 |
| 3   | [Invoking a Language Feature (Hover Provider)][WorkflowInvokingALanguageFeatureHoverProvider]                  | [`Cocoon`][Cocoon] 🦋, [`Mountain`][Mountain] ⛰️, [`Sky`][Sky] 🌌, [`Rest`][Rest] ⛱️                            | A key example of bi-directional communication. An extension in [`Cocoon`][Cocoon] registers a provider through `MainContext`, [`Mountain`][Mountain] orchestrates the request, and the result is displayed in the workbench UI.                                  |
| 4   | [Saving a File with Save Participants][WorkflowSavingAFileWithSaveParticipants]                                | [`Rest`][Rest] ⛱️, [`Sky`][Sky] 🌌, [`Cocoon`][Cocoon] 🦋, [`Mountain`][Mountain] ⛰️                            | Explains the advanced process of intercepting a save event. An extension in [`Cocoon`][Cocoon] may modify a file, for example for formatting, before the document is written to disk.                                                                            |
| 5   | [Executing a Command from the Command Palette][WorkflowExecutingACommandFromTheCommandPalette]                 | [`Rest`][Rest] ⛱️, [`Sky`][Sky] 🌌, [`Mountain`][Mountain] ⛰️, [`Cocoon`][Cocoon] 🦋                            | Illustrates the unified command system. [`Mountain`][Mountain]'s command registry dispatches execution to a native Rust handler, a UI relay route, or a proxied command in [`Cocoon`][Cocoon].                                                                   |
| 6   | [Creating and Interacting with a Webview Panel][WorkflowCreatingAndInteractingWithAWebviewPanel]               | [`Cocoon`][Cocoon] 🦋, [`Mountain`][Mountain] ⛰️, [`Sky`][Sky] 🌌                                               | Details the full lifecycle of extension-contributed UI. [`Cocoon`][Cocoon] requests a panel, [`Mountain`][Mountain] manages the native webview window, and messages are proxied back and forth.                                                                  |
| 7   | [Creating and Interacting with an Integrated Terminal][WorkflowCreatingAndInteractingWithAnIntegratedTerminal] | [`Mountain`][Mountain] ⛰️, [`Sky`][Sky] 🌌, [`Cocoon`][Cocoon] 🦋                                               | A deep dive into native process management. [`Mountain`][Mountain] spawns a PTY process and streams its I/O to both the [`Sky`][Sky] renderer and the [`Cocoon`][Cocoon] extension host.                                                                         |
| 9   | [User Data Synchronization][WorkflowUserDataSynchronization]                                                   | [`Sky`][Sky] 🌌, [`Cocoon`][Cocoon] 🦋, [`Mountain`][Mountain] ⛰️                                               | Describes the current no-provider state of user data synchronization: the storage router and memento hydration, secret encryption and the limits of sync.                                                                                                        |
| 10  | [Running Extension Tests][WorkflowRunningExtensionTests]                                                       | [`Mountain`][Mountain] ⛰️, [`Cocoon`][Cocoon] 🦋, [`Sky`][Sky] 🌌                                               | Explains the Testing API flow: `TestProvider` registers controllers, proxies `ExtHostTesting` runs, and [`Sky`][Sky] publishes test results back to [`Cocoon`][Cocoon].                                                                                          |
| 11  | [Tier-Gated Implementation Selection][WorkflowTierGatedImplementationSelection]                                | [`Maintain`][Maintain] 💪🏻, [`Wind`][Wind] 🍃, [`Cocoon`][Cocoon] 🦋, [`Mountain`][Mountain] ⛰️, [`Sky`][Sky] 🌌 | Describes tier gating across [`Maintain`][Maintain], [`Wind`][Wind], [`Cocoon`][Cocoon], [`Mountain`][Mountain] and [`Sky`][Sky]: the capability table, generated `Tier.ts`, `BundlePlan`, `Rest Compile`/`Rest Bundle`, generated environment and tier routing. |

### Work in Progress (Documentation) 🚧

The following workflows are implemented in the codebase but are pending detailed
documentation.

- **Tree View Data Flow.**
    - Describes how the UI requests children for a tree view node.
    - Describes how [`Mountain`][Mountain] ⛰️ proxies this request to the
      correct `TreeDataProvider` in [`Cocoon`][Cocoon] 🦋.
- **Custom Editor Lifecycle.**
    - Details the process of opening a file in a custom editor.
    - Details handling edits and saving custom document data.
    - Details managing backups and reverts.
- **Debugging Session Lifecycle.**
    - Outlines the flow from launching a debug configuration to
      [`Mountain`][Mountain] ⛰️ starting a debug adapter.
    - Describes how debug events, such as breakpoints, step, and pause, are
      communicated between the UI, [`Mountain`][Mountain] ⛰️, and
      [`Cocoon`][Cocoon] 🦋.
- **Task Execution.**
    - Explains how tasks defined in `tasks.json` or by extensions are discovered
      and executed.
    - Explains how task output is piped to a terminal view.

---

## System Documentation 📖

The following documents provide in-depth system-level documentation
complementing these workflows. A comprehensive master index is available at
[`README.md`][README].

| Document                                         | Topics Covered                                                                                                                                                                              |
| ------------------------------------------------ | ------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- |
| [Architecture][Architecture]                     | System architecture, process model, IPC architecture, service layer design                                                                                                                  |
| [BuildPipeline][BuildPipeline]                   | Build stages, env propagation, profile system, artifact layout                                                                                                                              |
| [EditorCore][EditorCore]                         | Workbench adaptation, [`Wind`][Wind] 🍃 service layer, command dispatch, workbench variants                                                                                                 |
| [Polyfills][Polyfills]                           | Preload shim, `SkyBridge`, [`Cocoon`][Cocoon] 🦋 prelude, [`Rest`][Rest] ⛱️ transforms, [`Worker`][Worker] 🍩 service worker                                                                |
| [RustInfrastructure][RustInfrastructure]         | [`Common`][Common] 🧑🏻‍🏭 traits, [`Echo`][Echo] 📣 scheduler, [`Mountain`][Mountain] ⛰️, [`Mist`][Mist] 🌫️ DNS, [`Air`][Air] 🪁 daemon, [`Rest`][Rest] ⛱️ OXC, [`Vine`][Vine] 🌿 gRPC protocol |
| [InterComponentProtocol][InterComponentProtocol] | Tauri IPC, [`Vine`][Vine] 🌿 gRPC, `Spine` protocol, connection lifecycle, health monitoring                                                                                                |

---

## Per-Element Architecture 🏗️

Each Element with a `Documentation/GitHub/` directory has an `Architecture.md`
there. The companion document covers internal module structure, data flow, and
component-specific implementation details.

- All 17 Elements have an `Architecture.md` on disk.

| Element                   | Language   | Role                                        | Doc                                                                                                       |
| ------------------------- | ---------- | ------------------------------------------- | --------------------------------------------------------------------------------------------------------- |
| [`Air`][Air] 🪁           | Rust       | Background daemon                           | [Architecture][ArchitectureAir]                                                                           |
| [`Cache`][Cache] 📦       | Rust       | Process-wide mmap and canonical-path caches | [Architecture][ArchitectureCache]                                                                         |
| [`Cocoon`][Cocoon] 🦋     | TypeScript | Node.js extension host                      | [Architecture][ArchitectureCocoon]                                                                        |
| [`Common`][Common] 🧑🏻‍🏭     | Rust       | Abstract core library                       | [Architecture][ArchitectureCommon]                                                                        |
| [`Echo`][Echo] 📣         | Rust       | Work-stealing scheduler                     | [Architecture][ArchitectureEcho]                                                                          |
| [`Exchange`][Exchange] 🔁 | Rust       | Element-agnostic export plane               | [Architecture][ArchitectureExchange]                                                                      |
| [`Grove`][Grove] 🌳       | Rust       | WASM extension host                         | [Architecture][ArchitectureGrove]                                                                         |
| [`Maintain`][Maintain] 💪🏻 | Rust       | Build system and CI/CD toolkit              | [Architecture][ArchitectureMaintain]                                                                      |
| [`Mist`][Mist] 🌫️         | Rust       | DNS isolation server                        | [Architecture][ArchitectureMist]                                                                          |
| [`Mountain`][Mountain] ⛰️ | Rust       | Native backend (Tauri)                      | [Architecture][ArchitectureMountain]                                                                      |
| [`Rest`][Rest] ⛱️         | Rust       | OXC TypeScript compiler                     | [Architecture][ArchitectureRest]                                                                          |
| [`SideCar`][SideCar] 🚃   | Rust       | Vendored runtime manager                    | [Architecture][ArchitectureSideCar]                                                                       |
| [`Sky`][Sky] 🌌           | TypeScript | UI component layer                          | [Architecture][ArchitectureSky]                                                                           |
| [`Vine`][Vine] 🌿         | Protocol   | gRPC protocol definitions                   | [Architecture][ArchitectureVine]                                                                          |
| [`Water`][Water] 💧       | Rust       | Retired VS Code parity research archive     | [Architecture][ArchitectureWater]                                                                         |
| [`Wind`][Wind] 🍃         | TypeScript | Frontend service layer                      | [Architecture][ArchitectureWind]                                                                          |
| [`Worker`][Worker] 🍩     | TypeScript | Service worker                              | [Architecture][ArchitectureWorker]                                                                        |

---

## Related Documentation 📖

- [Architecture][Architecture] - system architecture and process model
- [InterComponentProtocol][InterComponentProtocol] - Tauri IPC, gRPC, and
  connection lifecycle
- [README][README] - master index for the system documentation set
- [Derivation][Derivation] - shared compile-time derivation engine and domain
  contract
- [Ownership/SharedPrimitives][SharedPrimitives] - canonical owner map for
  domain-neutral primitives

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
[WorkflowApplicationStartupAndHandshake]:
	https://github.com/CodeEditorLand/Land/blob/Current/Documentation/GitHub/Workflow/ApplicationStartupAndHandshake.md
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
[README]:
	https://github.com/CodeEditorLand/Land/blob/Current/Documentation/GitHub/README.md
[Architecture]:
	https://github.com/CodeEditorLand/Land/blob/Current/Documentation/GitHub/Architecture.md
[BuildPipeline]:
	https://github.com/CodeEditorLand/Land/blob/Current/Documentation/GitHub/BuildPipeline.md
[EditorCore]:
	https://github.com/CodeEditorLand/Land/blob/Current/Documentation/GitHub/EditorCore.md
[Polyfills]:
	https://github.com/CodeEditorLand/Land/blob/Current/Documentation/GitHub/Polyfills.md
[RustInfrastructure]:
	https://github.com/CodeEditorLand/Land/blob/Current/Documentation/GitHub/RustInfrastructure.md
[InterComponentProtocol]:
	https://github.com/CodeEditorLand/Land/blob/Current/Documentation/GitHub/InterComponentProtocol.md
[ArchitectureAir]:
	https://github.com/CodeEditorLand/Air/blob/Current/Documentation/GitHub/Architecture.md
[ArchitectureCache]:
	https://github.com/CodeEditorLand/Cache/blob/Current/Documentation/GitHub/Architecture.md
[ArchitectureCocoon]:
	https://github.com/CodeEditorLand/Cocoon/blob/Current/Documentation/GitHub/Architecture.md
[ArchitectureCommon]:
	https://github.com/CodeEditorLand/Common/blob/Current/Documentation/GitHub/Architecture.md
[ArchitectureEcho]:
	https://github.com/CodeEditorLand/Echo/blob/Current/Documentation/GitHub/Architecture.md
[ArchitectureExchange]:
	https://github.com/CodeEditorLand/Exchange/blob/Current/Documentation/GitHub/Architecture.md
[ArchitectureGrove]:
	https://github.com/CodeEditorLand/Grove/blob/Current/Documentation/GitHub/Architecture.md
[ArchitectureMaintain]:
	https://github.com/CodeEditorLand/Maintain/blob/Current/Documentation/GitHub/Architecture.md
[ArchitectureMist]:
	https://github.com/CodeEditorLand/Mist/blob/Current/Documentation/GitHub/Architecture.md
[ArchitectureMountain]:
	https://github.com/CodeEditorLand/Mountain/blob/Current/Documentation/GitHub/Architecture.md
[ArchitectureRest]:
	https://github.com/CodeEditorLand/Rest/blob/Current/Documentation/GitHub/Architecture.md
[ArchitectureSideCar]:
	https://github.com/CodeEditorLand/SideCar/blob/Current/Documentation/GitHub/Architecture.md
[ArchitectureSky]:
	https://github.com/CodeEditorLand/Sky/blob/Current/Documentation/GitHub/Architecture.md
[ArchitectureVine]:
	https://github.com/CodeEditorLand/Vine/blob/Current/Documentation/GitHub/Architecture.md
[ArchitectureWind]:
	https://github.com/CodeEditorLand/Wind/blob/Current/Documentation/GitHub/Architecture.md
[ArchitectureWorker]:
	https://github.com/CodeEditorLand/Worker/blob/Current/Documentation/GitHub/Architecture.md
[ArchitectureWater]: https://github.com/CodeEditorLand/Water/blob/Current/Documentation/GitHub/Architecture.md
[Derivation]: https://github.com/CodeEditorLand/Land/blob/Current/Documentation/GitHub/Derivation.md
[SharedPrimitives]: https://github.com/CodeEditorLand/Land/blob/Current/Documentation/GitHub/Ownership/SharedPrimitives.md
