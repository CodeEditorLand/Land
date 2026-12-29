# Land Project Architecture

A high-level overview of the architecture and the core workflows that drive the
application.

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
    - Runs the [Vine][Vine] 🌿 gRPC server.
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
      through `SkyBridge` (182 `sky://` channels in the generated
      `SkyChannels.ts`).
- [**`Cocoon`**][Cocoon] 🦋 (TypeScript application):
    - The default single-process `Node.js` host of the vanilla VS Code
      `extensionHostProcess.js` from [`Rest`][Rest] ⛱️ (`CocoonInProcess`).
    - The `CocoonChild` (`LAND_EXTHOST_CHILD=1`), `WebWorker`, and `Stdio`
      hosting variants remain available.
    - Hosts the vanilla extension host over `RPCProtocol` / `MainContext` /
      `ExtHostContext`.
    - Relays `MainContext` calls to [`Mountain`][Mountain] ⛰️ over
      [Vine][Vine] 🌿 gRPC; reverse calls from [`Mountain`][Mountain] ⛰️ and
      [`Sky`][Sky] 🌌 dispatch through `Protocol/Reverse.ts`.
    - Reads its initialization payload from `LAND_INIT_DATA_FILE` when
      [`Mountain`][Mountain] ⛰️ supplies it.
- [**`Grove`**][Grove] 🌳 (Rust/WASM):
    - The Rust/WASM extension host running extensions in a `Wasmtime` sandbox.
    - Provides the `extension-host` capability; it is not a store.
- [**`Exchange`**][Exchange] 🔁 (Rust):
    - The Element-agnostic export plane.
    - Scans each Element's Composite assembly as source, projects
      `Composite::Vocabulary::Export::Export::Struct` records, resolves
      `Requires`/`Provides`, and publishes the `Store::Interface::Export`
      family.
- [**`Water`**][Water] 💧 (Rust, research archive):
    - Retired `VS Code` parity research archive excluded from the root `Cargo`
      workspace; no generation or build role.
- [**`Maintain`**][Maintain] 💪🏻 (Rust CLI):
    - Owns the build, update, and format CLI and generated trees:
      `Codegen Protocol`, `Codegen Surface` and `Codegen LanguageFeatureSurface`
      emit [`Mountain`][Mountain] ⛰️'s `Configuration/Generated/Surface/` tree and
      [`Vine`][Vine] 🌿's `Configuration/Generated/` tree; `Codegen Reverse` and
      `Codegen MainThreadProtocol` emit [`Cocoon`][Cocoon] 🦋's
      `Source/Protocol/Generated/` tree.
    - Owns the build, update, and format CLI.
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
  [Vine][Vine] 🌿 gRPC on loopback with a session token and optional TLS.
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
  [Common][Common] 🧑🏻‍🏭's runtime loader falls back to `false`/`false`. `Record`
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

Each workflow below is a step-by-step guide.

| #   | Workflow                                                                                                           | Elements                                                                                                        | Description                                                                                                                                                                                                                                                      |
| --- | ------------------------------------------------------------------------------------------------------------------ | --------------------------------------------------------------------------------------------------------------- | ---------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- |
| 1   | [Application Startup and Handshake](Workflow/ApplicationStartupAndHandshake.md)                                    | [`Mountain`][Mountain] ⛰️, [`Cocoon`][Cocoon] 🦋, [`Rest`][Rest] ⛱️, [`Wind`][Wind] 🍃, [`Sky`][Sky] 🌌         | Describes the complete end-to-end process of launching [`Mountain`][Mountain], spawning [`Cocoon`][Cocoon], handshaking with the default in-process vanilla extension host, and establishing a stable, initialized state for both the UI and the extension host. |
| 2   | [Opening a File from the UI](Workflow/OpeningAFileFromTheUI.md)                                                    | [`Rest`][Rest] ⛱️, [`Wind`][Wind] 🍃, [`Sky`][Sky] 🌌, [`Mountain`][Mountain] ⛰️                                | Details the flow from a user clicking a file in the workbench Explorer to the content being read from disk by [`Mountain`][Mountain] and rendered in the editor.                                                                                                 |
| 3   | [Invoking a Language Feature (Hover Provider)](Workflow/InvokingALanguageFeatureHoverProvider.md)                  | [`Cocoon`][Cocoon] 🦋, [`Mountain`][Mountain] ⛰️, [`Sky`][Sky] 🌌, [`Rest`][Rest] ⛱️                            | A key example of bi-directional communication. An extension in [`Cocoon`][Cocoon] registers a provider through `MainContext`, [`Mountain`][Mountain] orchestrates the request, and the result is displayed in the workbench UI.                                  |
| 4   | [Saving a File with Save Participants](Workflow/SavingAFileWithSaveParticipants.md)                                | [`Rest`][Rest] ⛱️, [`Sky`][Sky] 🌌, [`Cocoon`][Cocoon] 🦋, [`Mountain`][Mountain] ⛰️                            | Explains the advanced process of intercepting a save event. An extension in [`Cocoon`][Cocoon] may modify a file, for example for formatting, before the document is written to disk.                                                                            |
| 5   | [Executing a Command from the Command Palette](Workflow/ExecutingACommandFromTheCommandPalette.md)                 | [`Rest`][Rest] ⛱️, [`Sky`][Sky] 🌌, [`Mountain`][Mountain] ⛰️, [`Cocoon`][Cocoon] 🦋                            | Illustrates the unified command system. [`Mountain`][Mountain]'s command registry dispatches execution to a native Rust handler, a UI relay route, or a proxied command in [`Cocoon`][Cocoon].                                                                   |
| 6   | [Creating and Interacting with a Webview Panel](Workflow/CreatingAndInteractingWithAWebviewPanel.md)               | [`Cocoon`][Cocoon] 🦋, [`Mountain`][Mountain] ⛰️, [`Sky`][Sky] 🌌                                               | Details the full lifecycle of extension-contributed UI. [`Cocoon`][Cocoon] requests a panel, [`Mountain`][Mountain] manages the native webview window, and messages are proxied back and forth.                                                                  |
| 7   | [Creating and Interacting with an Integrated Terminal](Workflow/CreatingAndInteractingWithAnIntegratedTerminal.md) | [`Mountain`][Mountain] ⛰️, [`Sky`][Sky] 🌌, [`Cocoon`][Cocoon] 🦋                                               | A deep dive into native process management. [`Mountain`][Mountain] spawns a PTY process and streams its I/O to both the [`Sky`][Sky] renderer and the [`Cocoon`][Cocoon] extension host.                                                                         |
| 9   | [User Data Synchronization](Workflow/UserDataSynchronization.md)                                                   | [`Sky`][Sky] 🌌, [`Cocoon`][Cocoon] 🦋, [`Mountain`][Mountain] ⛰️                                               | Describes the current no-provider state of user data synchronization: the storage router and memento hydration, secret encryption and the limits of sync.                                                                                                        |
| 10  | [Running Extension Tests](Workflow/RunningExtensionTests.md)                                                       | [`Mountain`][Mountain] ⛰️, [`Cocoon`][Cocoon] 🦋, [`Sky`][Sky] 🌌                                               | Explains the Testing API flow: `TestProvider` registers controllers, proxies `ExtHostTesting` runs, and [`Sky`][Sky] publishes test results back to [`Cocoon`][Cocoon].                                                                                          |
| 11  | [Tier-Gated Implementation Selection](Workflow/TierGatedImplementationSelection.md)                                | [`Maintain`][Maintain] 💪🏻, [`Wind`][Wind] 🍃, [`Cocoon`][Cocoon] 🦋, [`Mountain`][Mountain] ⛰️, [`Sky`][Sky] 🌌 | Describes tier gating across [`Maintain`][Maintain], [`Wind`][Wind], [`Cocoon`][Cocoon], [`Mountain`][Mountain] and [`Sky`][Sky]: the capability table, generated `Tier.ts`, `BundlePlan`, `Rest Compile`/`Rest Bundle`, generated environment and tier routing. |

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
[`README.md`](README.md).

| Document                                            | Topics Covered                                                                                                                                                                              |
| --------------------------------------------------- | ------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- |
| [Architecture](Architecture.md)                     | System architecture, process model, IPC architecture, service layer design                                                                                                                  |
| [BuildPipeline](BuildPipeline.md)                   | Build stages, env propagation, profile system, artifact layout                                                                                                                              |
| [EditorCore](EditorCore.md)                         | Workbench adaptation, [`Wind`][Wind] 🍃 service layer, command dispatch, workbench variants                                                                                                 |
| [Polyfills](Polyfills.md)                           | Preload shim, `SkyBridge`, [`Cocoon`][Cocoon] 🦋 prelude, [`Rest`][Rest] ⛱️ transforms, [`Worker`][Worker] 🍩 service worker                                                                |
| [RustInfrastructure](RustInfrastructure.md)         | [`Common`][Common] 🧑🏻‍🏭 traits, [`Echo`][Echo] 📣 scheduler, [`Mountain`][Mountain] ⛰️, [`Mist`][Mist] 🌫️ DNS, [`Air`][Air] 🪁 daemon, [`Rest`][Rest] ⛱️ OXC, [`Vine`][Vine] 🌿 gRPC protocol |
| [InterComponentProtocol](InterComponentProtocol.md) | Tauri IPC, [`Vine`][Vine] 🌿 gRPC, `Spine` protocol, connection lifecycle, health monitoring                                                                                                |

---

## Per-Element Architecture 🏗️

Each Element with a `Documentation/GitHub/` directory has an `Architecture.md`
there. The companion document covers internal module structure, data flow, and
component-specific implementation details.

- All 17 Elements have an `Architecture.md` on disk.

| Element                   | Language   | Role                                        | Doc                                                                                                          |
| ------------------------- | ---------- | ------------------------------------------- | ------------------------------------------------------------------------------------------------------------ |
| [`Air`][Air] 🪁           | Rust       | Background daemon                           | [Architecture](https://github.com/CodeEditorLand/Air/tree/Current/Documentation/GitHub/Architecture.md)      |
| [`Cache`][Cache] 📦       | Rust       | Process-wide mmap and canonical-path caches | [Architecture](https://github.com/CodeEditorLand/Cache/tree/Current/Documentation/GitHub/Architecture.md)    |
| [`Cocoon`][Cocoon] 🦋     | TypeScript | Node.js extension host                      | [Architecture](https://github.com/CodeEditorLand/Cocoon/tree/Current/Documentation/GitHub/Architecture.md)   |
| [`Common`][Common] 🧑🏻‍🏭     | Rust       | Abstract core library                       | [Architecture](https://github.com/CodeEditorLand/Common/tree/Current/Documentation/GitHub/Architecture.md)   |
| [`Echo`][Echo] 📣         | Rust       | Work-stealing scheduler                     | [Architecture](https://github.com/CodeEditorLand/Echo/tree/Current/Documentation/GitHub/Architecture.md)     |
| [`Exchange`][Exchange] 🔁 | Rust       | Element-agnostic export plane               | [Architecture](https://github.com/CodeEditorLand/Exchange/tree/Current/Documentation/GitHub/Architecture.md) |
| [`Grove`][Grove] 🌳       | Rust       | WASM extension host                         | [Architecture](https://github.com/CodeEditorLand/Grove/tree/Current/Documentation/GitHub/Architecture.md)    |
| [`Maintain`][Maintain] 💪🏻 | Rust       | Build system and CI/CD toolkit              | [Architecture](https://github.com/CodeEditorLand/Maintain/tree/Current/Documentation/GitHub/Architecture.md) |
| [`Mist`][Mist] 🌫️         | Rust       | DNS isolation server                        | [Architecture](https://github.com/CodeEditorLand/Mist/tree/Current/Documentation/GitHub/Architecture.md)     |
| [`Mountain`][Mountain] ⛰️ | Rust       | Native backend (Tauri)                      | [Architecture](https://github.com/CodeEditorLand/Mountain/tree/Current/Documentation/GitHub/Architecture.md) |
| [`Rest`][Rest] ⛱️         | Rust       | OXC TypeScript compiler                     | [Architecture](https://github.com/CodeEditorLand/Rest/tree/Current/Documentation/GitHub/Architecture.md)     |
| [`SideCar`][SideCar] 🚃   | Rust       | Vendored runtime manager                    | [Architecture](https://github.com/CodeEditorLand/SideCar/tree/Current/Documentation/GitHub/Architecture.md)  |
| [`Sky`][Sky] 🌌           | TypeScript | UI component layer                          | [Architecture](https://github.com/CodeEditorLand/Sky/tree/Current/Documentation/GitHub/Architecture.md)      |
| [`Vine`][Vine] 🌿         | Protocol   | gRPC protocol definitions                   | [Architecture](https://github.com/CodeEditorLand/Vine/tree/Current/Documentation/GitHub/Architecture.md)     |
| [`Water`][Water] 💧       | Rust       | Retired VS Code parity research archive     | [Architecture](https://github.com/CodeEditorLand/Water/tree/Current/Documentation/GitHub/Architecture.md)    |
| [`Wind`][Wind] 🍃         | TypeScript | Frontend service layer                      | [Architecture](https://github.com/CodeEditorLand/Wind/tree/Current/Documentation/GitHub/Architecture.md)     |
| [`Worker`][Worker] 🍩     | TypeScript | Service worker                              | [Architecture](https://github.com/CodeEditorLand/Worker/tree/Current/Documentation/GitHub/Architecture.md)   |

---

## Related Documentation 📖

- [Architecture](Architecture.md) - system architecture and process model
- [InterComponentProtocol](InterComponentProtocol.md) - Tauri IPC, gRPC, and
  connection lifecycle
- [README](README.md) - master index for the system documentation set

---

**Project Maintainers:** Source Open
([Source/Open@Editor.Land](mailto:Source/Open@Editor.Land)) |
[GitHub Repository](https://github.com/CodeEditorLand/Land) |
[Report an Issue](https://github.com/CodeEditorLand/Land/issues)

---

## Reference Links 🔗

[Air]: https://GitHub.Com/CodeEditorLand/Air
[Cache]: https://GitHub.Com/CodeEditorLand/Cache
[Cocoon]: https://GitHub.Com/CodeEditorLand/Cocoon
[Common]: https://GitHub.Com/CodeEditorLand/Common
[Echo]: https://GitHub.Com/CodeEditorLand/Echo
[Editor]: https://GitHub.Com/DependencyCodeEditorLand/Editor
[Exchange]: https://GitHub.Com/CodeEditorLand/Exchange
[Grove]: https://GitHub.Com/CodeEditorLand/Grove
[Land]: https://GitHub.Com/CodeEditorLand/Land
[Maintain]: https://GitHub.Com/CodeEditorLand/Maintain
[Mist]: https://GitHub.Com/CodeEditorLand/Mist
[Mountain]: https://GitHub.Com/CodeEditorLand/Mountain
[Rest]: https://GitHub.Com/CodeEditorLand/Rest
[SideCar]: https://GitHub.Com/CodeEditorLand/SideCar
[Sky]: https://GitHub.Com/CodeEditorLand/Sky
[Vine]: https://GitHub.Com/CodeEditorLand/Vine
[Water]: https://GitHub.Com/CodeEditorLand/Water
[Wind]: https://GitHub.Com/CodeEditorLand/Wind
[Worker]: https://GitHub.Com/CodeEditorLand/Worker
