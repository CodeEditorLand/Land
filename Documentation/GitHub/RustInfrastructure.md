# Rust Infrastructure

Every `Rust` component in the [**Land**][Land] 🏞️ system: the abstract common
library, the native backend application, the task scheduler, and all supporting
`Rust` services. These components form the native foundation that the entire
editor is built upon.

Shared mechanisms live in the `Substrate/` crates (`Hosted`, `Eliminate`,
`Projective`, `Store`, `Compositional`, `Constructive`, and the other Substrate
crates); build composition lives in [`Maintain`][Maintain] 💪🏻 (including
`Maintain::Build::Transaction::Mountain`). [`Mountain`][Mountain] ⛰️'s
`Element/Mountain/Configuration/Build.rs` is a thin Tauri hook.

---

## Table of Contents 📑

1. [Component Summary](#component-summary)
2. [Common: Abstract Core Library](#common-abstract-core-library)
3. [Echo: Work-Stealing Task Scheduler](#echo-work-stealing-task-scheduler)
4. [Mountain: Native Backend Application](#mountain-native-backend-application)
5. [Mist: Loopback DNS Library](#mist-loopback-dns-library)
6. [Air: Background Daemon](#air-background-daemon)
7. [Rest: OXC TypeScript Compiler](#rest-oxc-typescript-compiler)
8. [SideCar: Vendored Runtime Manager](#sidecar-vendored-runtime-manager)
9. [Grove: WASM Extension Host](#grove-wasm-extension-host)
10. [Vine: gRPC Protocol Definitions](#vine-grpc-protocol-definitions)
11. [Rust Build Configuration](#rust-build-configuration)
12. [Related Documentation](#related-documentation)

---

## Component Summary 📋

| Component                 | Crate Type         | Edition | Key Dependencies                                                                                                                   | Role                                                                                                                                                        |
| ------------------------- | ------------------ | ------- | ---------------------------------------------------------------------------------------------------------------------------------- | ----------------------------------------------------------------------------------------------------------------------------------------------------------- |
| [`Common`][Common] 🧑🏻‍🏭     | Library            | 2024    | `Composite`, `Compositional`, `Hosted`, `Store`, tauri, async-trait, serde, tokio                                                  | Shared contracts, DTOs, error types, telemetry and transport helpers, `EffectSmol` async results                                                            |
| [`Echo`][Echo] 📣         | Library            | 2024    | tokio, crossbeam-deque, [`Common`][Common] 🧑🏻‍🏭                                                                                      | Priority work-stealing task scheduler                                                                                                                       |
| [`Mountain`][Mountain] ⛰️ | Binary+Library     | 2024    | [`Common`][Common] 🧑🏻‍🏭, [`Echo`][Echo] 📣, [`Mist`][Mist] 🌫️, [`Air`][Air] 🪁, [`Vine`][Vine] 🌿, tauri, tokio, tonic, portable-pty | Primary `Tauri` application, `gRPC` server                                                                                                                  |
| [`Mist`][Mist] 🌫️         | Library            | 2024    | [`Common`][Common] 🧑🏻‍🏭, optional hickory-server, hickory-proto, tokio, reqwest                                                      | Opt-in loopback DNS for the explicit `editor.land` zone                                                                                                     |
| [`Air`][Air] 🪁           | Binary+Library     | 2024    | tokio, tonic, reqwest, [`Common`][Common] 🧑🏻‍🏭, optional [`Mist`][Mist] 🌫️                                                           | Background daemon (updates, indexing, crypto)                                                                                                               |
| [`Rest`][Rest] ⛱️         | Binary+Library     | 2024    | oxc_allocator, oxc_parser, oxc_transformer, [`Common`][Common] 🧑🏻‍🏭                                                                  | `OXC`-based `TypeScript` compiler                                                                                                                           |
| [`Exchange`][Exchange] 🔁 | Binary+Library     | 2024    | `Composite`, `Compositional`, `Hosted`, `Store`, `Syntactic`, anyhow, clap                                                         | Element-agnostic export registry                                                                                                                            |
| [`Maintain`][Maintain] 💪🏻 | Binary+Library     | 2024    | `Composite`, [`Common`][Common] 🧑🏻‍🏭, `Compositional`, `Hosted`, `Identity`, `Store`, clap                                           | Build, update, format, codegen and repository CLI                                                                                                           |
| [`Cache`][Cache] 📦       | Library            | 2024    | [`Common`][Common] 🧑🏻‍🏭, `Composite`, `Lexeme`, `Store`, bbtree, moka, memmap2                                                       | Process-wide caching primitives                                                                                                                             |
| [`SideCar`][SideCar] 🚃   | Library+3 Binaries | 2024    | [`Common`][Common] 🧑🏻‍🏭, `Composite`, `Hosted`, `Lexeme`, clap, reqwest, tokio, zip                                                  | Vendored `Node.js` binary manager (`Download`, [`SideCar`][SideCar], `SideCarServe`)                                                                        |
| [`Grove`][Grove] 🌳       | Library+Binary     | 2024    | [`Common`][Common] 🧑🏻‍🏭, wasmtime, tonic, clap                                                                                       | WASM sandbox for WASM-compiled extensions                                                                                                                   |
| [`Vine`][Vine] 🌿         | Library            | 2024    | tonic-prost-build, prost, tonic-prost                                                                                              | `gRPC` protocol definitions (`Element/Vine/Proto/Vine.proto`); compiled stubs consumed by [`Mountain`][Mountain] ⛰️, [`Cocoon`][Cocoon] 🦋, [`Air`][Air] 🪁 |

### Dependency Graph 🗺️

```mermaid
graph TB
    Common[Common<br/>abstract foundation] --> Echo[Echo]
    Common --> Mist[Mist]
    Common --> Rest[Rest]
    Common --> SideCar[SideCar]
    Common --> Grove[Grove]
    Common --> Air
    Echo --> Mountain[Mountain<br/>Tauri App, gRPC Host]
    Mist -.->|optional| Mountain
    Mist -.->|optional| Air
    Rest --> Mountain
    SideCar -.->|build time| Mountain
    Grove --> Mountain
    Vine[Vine<br/>gRPC proto definitions] --> Mountain
    Vine --> Air
    Mountain --> Air[Air<br/>background daemon, optional]
```

---

## [`Common`][Common] 🧑🏻‍🏭: Abstract Core Library 📚

The [`Common`][Common] 🧑🏻‍🏭 crate is the shared contract layer of
[**Land**][Land] 🏞️'s native backend. It declares what the system can do, not
how: contracts, DTOs, error types, transport and telemetry helpers. Concrete
hosts implement its traits.

### Trait Architecture 🧩

Every application capability is defined as an async trait. The filesystem read
contract is split from the write contract so read-only consumers depend on read
capability alone:

```rust
#[async_trait]
pub trait Trait: Environment::RuntimeEnvironment + Send + Sync {
    async fn ReadFile(&self, Path: &PathBuf) -> Result<Vec<u8>, Common::ErrorCommon>;
}
```

The contract lives at
`Element/Common/Configuration/Source/Workbench/FileSystem/Contract/Reader.rs`;
`Writer`, `Watcher` and `Provider` are sibling contracts in the same module.

### Defined Service Interfaces 🧩

| Contract                                                                                              | Domain                    | Methods                                                                    |
| ----------------------------------------------------------------------------------------------------- | ------------------------- | -------------------------------------------------------------------------- |
| `FileSystem::{Reader,Writer,Watcher,Provider}`                                                        | File operations           | read, write, stat, read directory, create, delete, rename, copy, watch     |
| `Configuration::{Provider,Inspector}`                                                                 | Settings management       | get, inspect, update, onDidChange                                          |
| `Terminal::Provider`                                                                                  | PTY management            | create, sendText, dispose, show, hide, process id, resize                  |
| `UserInterface::Provider`                                                                             | Native dialogs            | showMessage, showOpenDialog, showSaveDialog, showQuickPick, showInputBox   |
| `Window`                                                                                              | Window/editor surface     | active editor, visible editors, tabs, window state, color theme, terminals |
| `ExtensionManagement`                                                                                 | Extension discovery       | scan, getExtensions, getExtension                                          |
| `Storage::Provider`                                                                                   | Key-value storage         | get, update, get all, set all, sync payload                                |
| `Secret::Provider`                                                                                    | OS keychain               | get, store, delete                                                         |
| `Search`                                                                                              | Workspace search          | text search                                                                |
| `Command::Executor`                                                                                   | Command execution         | execute                                                                    |
| `Authentication`, `Chat`, `Comments`, `Debug`, `Decoration`, `Diagnostic`, `Document`, `CustomEditor` | Extension-facing services | provider registration, session, diagnostics, document and editor contracts |

### Effect System ⚡

[`Common`][Common] 🧑🏻‍🏭 carries both a Rust effect type and the TypeScript
`EffectSmol` async-result helpers. The Rust
`Runtime::Effect::Action::EffectActionRow` wraps an asynchronous operation as a
first-class value:

```rust
pub struct Struct<TCapability, TError, TOutput> {
    pub Function: Arc<
        dyn Fn(TCapability) -> Pin<Box<dyn Future<Output = Result<TOutput, TError>> + Send>>
            + Send
            + Sync,
    >,
}
```

`EffectSmol` (`Element/Common/Configuration/Source/EffectSmol.ts`) models an
async result as `Async<T, E>`, with `succeed`, `fail`, `from`, `try`, `map`,
`flatMap`, `catch`, `timeout`, `abortable` and `sleep` helpers:

```ts
export type Async<T, E extends string = string> = AsyncResult<T, E>;

export { default as Async } from "./EffectSmol/Value/Async.js";
```

Effects flow: **[`Cocoon`][Cocoon] 🦋 (extension host)** --`gRPC` `Relay`-->
[**Mountain**][Mountain] ⛰️ --execute contract--> **result** --`gRPC`-->
[**Cocoon**][Cocoon] 🦋. Extensions request native operations without knowing
whether the implementation runs in `Rust`, `Node.js`, or `WASM`.

### Data Transfer Objects 📦

[`Common`][Common] 🧑🏻‍🏭 defines DTOs shared across all components:

| DTO                                               | Fields                                                  | Used By                     |
| ------------------------------------------------- | ------------------------------------------------------- | --------------------------- |
| `Configuration::DTO::Target`                      | Global, Workspace, WorkspaceFolder targets              | Configuration operations    |
| `FileSystem::DTO::Stat`                           | path, type (file/dir/symlink), size, mtime, permissions | All file operations         |
| `Workspace::DTO::Folder::WorkspaceFolder`         | URI, Name, Index                                        | Workspace folder management |
| `Workspace::DTO::Search::SearchOptions`           | Folder, Includes, Excludes, ignore-file flags           | Search operations           |
| `Terminal::ShellIntegration::DTO::ShellExecution` | command line, cwd, exit code                            | Terminal shell integration  |
| `Debug::DTO::Session::DebugSession`               | session identity, configuration, parent session         | Debug session management    |

### Container / Carrier Algebra and Type Ontology 📐

The canonical type system is the Container / Carrier Algebra: `Carrier<S: Sort>`
is the typed semantic carrier family;
`Carrier<EntitySort> = Entity = Container/Notice | Link | Facet | Channel | Placeholder | Atom`;
`Container<Subject: Kind, ...18 slot generics>` is the universal row/constructor
and `Notice<Subject: Kind> = Container<Subject: Kind>` is its Item/communication
alias; `Row<Subject> = Item<Subject> = Container<Subject>`;
`Link<R> = Container<RelationSubject<R>>` with `Edge<R> = Link<R>` and closed
`RelationKind::Enum`/`Relation` markers; `Facet = Container<FacetKind>` with
typed `Facets`; core `Channel`/`NoticeChannelRoute`/`NoticeChannelDelivery`;
typed `Placeholder<Container = ContainerRef, Notice = EntityID>` holes; and the
single measurement unit `1 Container = 1 C` with
`ContainerCount`/`ContainerWeight`/
`ContainerRatio`/`ContainerMeasure`/`ContainerDimension::Enum`.

The generic core lives in the domain-neutral `Substrate/Carrier` crate (package
and library `Carrier`, root `Source/Library.rs`) shared by
`Store`/`Tabular`/`Fact`, `Rest`, `Maintain` and `Common`; `Common::Notice` does
`pub use Carrier::*;` and adds Common domain subjects and aliases
(`SurfaceKind`, `TypeShapeKind`, `GapKind`, `ProcessKind`, `KnowledgeKind`,
`EffectKind`, `Define_Notice_Kind!`, and the domain row aliases). Substrate
crates import `Carrier::X`; Elements and Maintain import `Common::Notice::X`.
`Surface` is a thin domain namespace/alias for `Notice<SurfaceKind>` with closed
`Kind`/`Pattern`/`State`/`Validate`/`Measurement`/`Descriptor` namespaces and
`TypeShape`/`Gap`/`Report`/`Project`/`Operation`/`Process`/`Knowledge`/`Effect`/
`Facet`/`Channel`/`Mapping` views, not a parallel root. The Canonical Type
Ontology layer (`TypeDescriptor` = Container row with
`TypeID = NoticeID/EntityID`, `TypeRegistry`, `TypeGraph`, `TypeRelation`,
`TypeInstance`, `TypeSchema`, `TypeField`, `TypeLink`, `TypeRole`, `Capability`,
`MetaType`, `UniversalType`) lives at `Substrate/Carrier/Source/Ontology.rs` +
`Source/Ontology/**`, re-exported at the Carrier root and through
`Common::Notice`; the migration owner lives at
`Substrate/Carrier/Source/Ontology/Migration.rs` + `Migration/**` (curated
metadata rows keyed by stable `TypeID` in `Manifest/*`, plus derived
`Inventory::Snapshot` rows derived in memory by `Maintain.SourceInventory` and
  cached at `Target/Knowledge.redb#DerivedSourceInventory` only by the explicit
  `SourceInventory` CLI cache; there is no catalog derivation row or gate). See
[Container / Carrier Algebra][ContainerCarrierAlgebraDoc].

### [`Common`][Common] 🧑🏻‍🏭 Error Type 🔬

`Error::Common::ErrorCommon` is the shared error type for every contract:

```rust
pub enum Enum {
    FileSystemIO { Path: PathBuf, Description: String },
    FileSystemNotFound(PathBuf),
    FileSystemPermissionDenied { Path: PathBuf, Reason: String },
    ConfigurationUpdate { Key: String, Description: String },
    NotImplemented { FeatureName: String },
    // ... filesystem, configuration, command, language-provider,
    // test, TreeView/Webview, secret, serialization and catch-all variants
}
```

---

## [`Echo`][Echo] 📣: Work-Stealing Task Scheduler ⚡

[`Echo`][Echo] 📣 is a bounded work-stealing task scheduler designed as the core
execution engine for [`Mountain`][Mountain] ⛰️'s async workloads.

### Scheduling Architecture ⚡

```mermaid
graph TB
    Task[Task submission] --> Scheduler[Echo Scheduler]
    Scheduler --> Priority[Priority Queue<br/>BTreeMap]
    Scheduler --> Stealing[Work-Stealing Deques<br/>crossbeam-deque]
    Scheduler --> Tokio[Tokio Runtime]

    Priority --> High[High priority<br/>user interactions, UI]
    Priority --> Normal[Normal priority<br/>file ops, config]
    Priority --> Low[Low priority<br/>indexing, search]

    Stealing --> Worker1[Worker thread 1<br/>injector/stealer pair]
    Stealing --> Worker2[Worker thread 2<br/>injector/stealer pair]
    Stealing --> WorkerN[Worker thread N<br/>injector/stealer pair]
    Worker1 -.->|steal when idle| Worker2
    Worker2 -.->|steal when idle| WorkerN
    WorkerN -.->|steal when idle| Worker1

    Tokio --> Spawn[Echo::spawn yields to tokio::spawn]
    Spawn --> Ordering[Priority ordering preserved]
```

### Key Properties 🔐

| Property            | Implementation                       | Benefit                           |
| ------------------- | ------------------------------------ | --------------------------------- |
| Bounded capacity    | Fixed-size deque per worker          | Predictable memory usage          |
| Lock-free           | crossbeam-deque atomic operations    | No mutex contention under load    |
| Priority tiers      | High/Normal/Low separate deques      | UI responsiveness under heavy I/O |
| Work stealing       | Idle workers steal from random peers | Full CPU utilization              |
| `Tokio` integration | `Echo::spawn()` returns `JoinHandle` | Seamless async `Rust` usage       |

### Usage in [`Mountain`][Mountain] ⛰️ 💻

**`Echo scheduler usage in Mountain`**

```rust
// Mountain builds one scheduler and submits work by priority.
let scheduler = Echo::Scheduler::Builder::SchedulerBuilder::Create()
    .WithWorkerCount(num_cpus::get())
    .Build();

// High-priority: user-facing operations
scheduler.Submit(handle_user_input(), Echo::Task::Priority::TaskPriorityEnum::High);

// Normal: file operations
scheduler.Submit(read_file(path), Echo::Task::Priority::TaskPriorityEnum::Normal);

// Low: background indexing
scheduler.Submit(index_workspace(workspace), Echo::Task::Priority::TaskPriorityEnum::Low);
```

---

## [`Mountain`][Mountain] ⛰️: Native Backend Application 🏔️

[`Mountain`][Mountain] ⛰️ is the primary `Tauri` application that serves as the
native backend. It implements all traits from [`Common`][Common] 🧑🏻‍🏭, hosts the
`gRPC` server, manages application state, and orchestrates sidecar processes.

### Module Architecture 🏗️

```text
Element/Mountain/Configuration/Source/
    +-- Binary/
    |   +-- Main/
    |   |   +-- Entry.rs        - Application entry point
    |   |   +-- Entry/          - boot parse, state preparation, window build
    |   |   +-- AppLifecycle/   - setup hook, services, close, window lifecycle
    |   +-- Build/              - Tauri builder, localhost plugin, telemetry constants
    |   +-- IPC/                - Tauri command registrations
    |   +-- Service/            - Air startup and configuration initialization
    |   +-- Shutdown/           - scheduler shutdown and service teardown
    |
    +-- Environment/
    |   +-- Core/               - configuration and environment provider
    |   +-- Language/           - LanguageFeatureProvider
    |   +-- Workspace/          - workspace and filesystem provider
    |   +-- Interface/          - environment contracts
    |   +-- Runtime/            - runtime environment helpers
    |   +-- Transport/          - transport helpers
    |
    +-- ApplicationState/       - central state, DTOs, extension scanner
    +-- RunTime/                - ApplicationRunTime, Execute, Shutdown
    |
    +-- Vine/
    |   +-- Server.rs           - gRPC server module index
    |   +-- Server/Initialize.rs - mounts MountainService, CocoonService and RendererService
    |   +-- Server/MountainVinegRPCService.rs - MountainService handlers
    |   +-- Server/RendererService.rs - generic RendererService (Call/Notify/Cancel/OpenStream/Watch)
    |   +-- Server/VineHostImpl.rs - VineHost contract implementation
    |   +-- Client/             - client pool, connect/health and send/subscribe helpers
    |
    +-- ProcessManagement/
    |   +-- CocoonManagement.rs - Cocoon sidecar lifecycle
    |   +-- ServerManagement.rs - vanilla Node server lifecycle
    |   +-- InitializationData.rs - Startup payload construction
    |
    +-- IPC/
    |   +-- WindServiceHandlers/ - MountainIPCInvoke handlers
    |   +-- DevLog/              - dev-log and OTLP span emission
    |   +-- ChannelServer/       - channel server
    |   +-- TauriIPCServer/      - Tauri IPC server
    |
    +-- ExtensionManagement/   - Extension scanning and lifecycle
    +-- Track/                 - GenericRequest effect dispatch
    +-- RPC/                   - CocoonService and typed handlers
    +-- Shim/                  - SwallowMap and shim gate
    +-- Tile.rs                - manual surface tiles
    +-- LandFixTier.rs         - Runtime tier banner
```

### Application Startup 🚀

```mermaid
sequenceDiagram
    participant Main as fn main
    participant Builder as Tauri::Builder
    participant Setup as .setup hook
    participant AppState as ApplicationState
    participant Env as MountainEnvironment
    participant Runtime as ApplicationRunTime
    participant Background as Background task
    participant Config as Configuration
    participant Ext as ExtensionManagement
    participant Vine as Vine gRPC Server
    participant Cocoon as Cocoon sidecar

    Main->>Builder: Tauri::Builder::default()
    Builder->>Setup: .setup()
    Setup->>AppState: Create AppState
    Setup->>Env: Create MountainEnvironment (implements Common traits)
    Setup->>Runtime: Create ApplicationRunTime (wrapping Echo)
    Setup->>Background: Spawn tokio background task
    Background->>Config: 1. InitializeConfiguration()
    Config-->>AppState: Settings loaded
    Background->>Ext: 2. ExtensionManagement::scan()
    Ext-->>AppState: Extension registry populated
    Background->>Vine: 3. Vine::server::Initialize()
    Vine-->>Background: gRPC server on port 50051
    Background->>Cocoon: 4. InitializeCocoon()
    Background->>Cocoon: Spawn Node with Cocoon/Target/Bootstrap/Implementation/Cocoon/Main.js
    Cocoon->>Cocoon: Start gRPC server on port 50052 and import extensionHostProcess.js in-process
    Cocoon->>Cocoon: Ready → Initialized → RPC handshake with LAND_INIT_DATA_FILE
    Background->>Cocoon: Connect Vine client (ConnectToSideCar)
    Cocoon-->>Background: Extension host initialized
    Background-->>Main: System ready for user interaction
```

### Tauri Command Registration 💻

[`Mountain`][Mountain] ⛰️ registers `Tauri` commands in
`Element/Mountain/Configuration/Source/Binary/Main/Entry/Window.rs` and the
`Element/Mountain/Configuration/Source/Binary/IPC/` modules. The primary
renderer entry point is `MountainIPCInvoke`, which receives `{ method, params }`
and routes through
`Element/Mountain/Configuration/Source/IPC/WindServiceHandlers/DispatchMatch.rs`
to subsystem handlers; typed commands such as `MountainProvideHover` remain
registered for direct calls. Each command maps to a `Rust` function that:

1. Receives typed parameters from the `Tauri` invoke JSON
2. Performs the operation using [`Common`][Common] 🧑🏻‍🏭 trait implementations
3. Returns a typed result (or error)

**`Element/Mountain/Configuration/Source/Command/LanguageFeature/Commands/MountainProvideHover.rs`**

```rust
#[command]
pub async fn MountainProvideHover(
    application_handle: AppHandle<Wry>,
    uri: String,
    position: Value,
) -> Result<Value, String> {
    Hover::ProvideHoverImpl(application_handle, uri, position).await
}
```

### Process Management ⚙️

`Element/Mountain/Configuration/Source/ProcessManagement/` handles the lifecycle
of sidecar processes:

**[`Cocoon`][Cocoon] 🦋 Management:**

- Writes the runtime `CocoonInitData.json` payload and passes
  `LAND_INIT_DATA_FILE` to the sidecar
- Constructs the child environment (`PATH`, `VSCODE_PARENT_PID`,
  `LAND_EXTHOST_SOCKET`, gRPC ports, tier env vars)
- Spawns `Node.js` with `Cocoon/Target/Bootstrap/Implementation/Cocoon/Main.js`
- Connects the [`Vine`][Vine] 🌿 client to `127.0.0.1:50052` with a 30 s connect
  budget
- Monitors process health every 5 s and restarts on crash up to the
  `MaxRestartAttempts` ceiling (5)
- Sends `SIGTERM` on application shutdown

**[`Air`][Air] 🪁 startup:**

- `Element/Mountain/Configuration/Source/Binary/Service/AirStart.rs` resolves
  the [`Air`][Air] 🪁 binary and spawns it detached with `AIR_GRPC_ADDRESS`,
  `AIR_GRPC_BIND_ADDRESS` (`[::1]:50053`) and `AIR_LOG_DIR`
- Reaps the child and connects via [`Vine`][Vine] 🌿 as `air-main`
- Runs under the optional `AirIntegration` feature; [`Air`][Air] 🪁 is
  non-essential, so spawn or connect failures degrade to logged warnings

**Vanilla Node server:**

- `Element/Mountain/Configuration/Source/ProcessManagement/ServerManagement.rs`
  resolves `Rest/Target/Microsoft/VSCode/serve.js`, picks a loopback port,
  spawns `node serve.js --start-server`, waits for health and stops the child on
  shutdown

### Extension Scanner Cache 📦

Extension scanning uses a cache-first, two-path process:

| File                                                                                                            | Role                                                                                                                                             |
| --------------------------------------------------------------------------------------------------------------- | ------------------------------------------------------------------------------------------------------------------------------------------------ |
| `Element/Mountain/Configuration/Source/ApplicationState/Internal/ExtensionScanner/LoadFromCache.rs`             | Reads a runtime `extensions.manifest.json` from the binary directory or the Resources directory; returns descriptors in under 50 ms when present |
| `Element/Mountain/Configuration/Source/ApplicationState/Internal/ExtensionScanner/ScanAndPopulateExtensions.rs` | Tries the cache first; falls back to a live scan using `join_all` parallel directory walks                                                       |

`beforeBundleCommand` in `Element/Mountain/tauri.conf.json` is empty, so the
cache is not pre-baked at build time. When an `extensions.manifest.json` blob is
present it is loaded; otherwise the scanner falls through to the live parallel
scan.

**Cache freshness:** Dev-binary caches expire after 24 hours; bundled caches
skip the staleness check.

**User extension supplement:** On a cache hit, `ScanAndPopulateExtensions`
additionally live-scans user-writable paths (`~/.fiddee/extensions`,
`~/.land/extensions`) so VSIX-installed extensions are not hidden by the
manifest. Found entries overwrite same-ID cache entries, matching VS Code
semantics where an installed VSIX shadows a built-in of the same identifier.

**Per-TypeFilter cache:**
`Element/Mountain/Configuration/Source/IPC/WindServiceHandlers/ExtensionManagement/Extensions/ExtensionsGetInstalled.rs`
uses a per-TypeFilter `OnceLock` so repeated calls for the same filter type are
served from an in-process cache after the first resolution.

### Encryption Provider 🔑

[`Mountain`][Mountain] ⛰️ implements VS Code's `EncryptionMainService` contract
via three files in
`Element/Mountain/Configuration/Source/IPC/WindServiceHandlers/Shared/Encryption/`:

| File                                                                                         | IPC method           | Purpose                                                                                                                                                                                                                                          |
| -------------------------------------------------------------------------------------------- | -------------------- | ------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------ |
| `Element/Mountain/Configuration/Source/IPC/WindServiceHandlers/Shared/Encryption/Key.rs`     | (shared)             | Derives a machine-stable 256-bit key: `SHA-256("Land-Encryption-v1" ++ machine_UUID)` via `ring`. Cached in a process-wide `OnceLock`. Reads hardware UUID from `ioreg` (macOS), `/etc/machine-id` (Linux), or Registry `MachineGuid` (Windows). |
| `Element/Mountain/Configuration/Source/IPC/WindServiceHandlers/Shared/Encryption/Encrypt.rs` | `encryption:encrypt` | AES-256-GCM encryption. Generates a 12-byte random nonce per call; returns `base64(<nonce><ciphertext+tag>)`.                                                                                                                                    |
| `Element/Mountain/Configuration/Source/IPC/WindServiceHandlers/Shared/Encryption/Decrypt.rs` | `encryption:decrypt` | Reverses encrypt: base64-decode, split nonce, AES-256-GCM open. Returns empty string on corrupt input rather than crashing.                                                                                                                      |

Used by [`Cocoon`][Cocoon] 🦋's `context.secrets` API so extension credentials
and auth tokens are stored encrypted at rest on the host filesystem.

### Boot Path ⚡

[`Mountain`][Mountain] ⛰️'s boot path uses these mechanisms:

| Path                           | Mechanism                                                                                                                                                                                                                                                    |
| ------------------------------ | ------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------ |
| Extension scan (bundled build) | `extensions.manifest.json` cache read; under 50 ms when present                                                                                                                                                                                              |
| Extension scan (live fallback) | parallel `join_all` directory walks                                                                                                                                                                                                                          |
| Boot-path waits                | `tokio::sync::Notify` / channel-drain in `ExtensionsGetInstalled`, `WaitForClientConnection`, `LifecycleWhenPhase`, `DecorationTypeLifecycle`, `ProgressReport`, `RegisterCommand`, `EnqueueTreeViewEmit`, and the menubar debounce in `WindServiceHandlers` |
| Storage writes                 | debounced 100 ms; one disk write per burst                                                                                                                                                                                                                   |
| Nonce generation               | atomic counter                                                                                                                                                                                                                                               |

---

## [`Mist`][Mist] 🌫️: Loopback DNS Library 🌐

[`Mist`][Mist] 🌫️ is a library-only Element with no binary target. Its `DNS` and
`WebSocket` Cargo features are off by default; starting the loopback DNS server
requires the `DNS` feature and the runtime `MistDNS=Enabled` gate (also `1`,
`true` or `On`). [`Mountain`][Mountain] ⛰️ and [`Air`][Air] 🪁 depend on
[`Mist`][Mist] 🌫️ optionally for network isolation.

### DNS Zone Configuration 🌐

`Element/Mist/Configuration/Source/Zone/Record.rs` builds the SOA, NS and A
records for `editor.land.` with TTL 300:

```dns
editor.land.           IN SOA  ns1.editor.land. hostmaster.editor.land. (
    2025010100 ; serial
    86400      ; refresh
    7200       ; retry
    604800     ; expire
    3600       ; minimum TTL
)
editor.land.           IN NS   ns1.editor.land.
editor.land.           IN A    127.0.0.1
ns1.editor.land.       IN A    127.0.0.1
editor.editor.land.    IN A    127.0.0.0
www.editor.land.       IN A    127.0.0.1
localhost.editor.land. IN A    127.0.0.2
sidecar.editor.land.   IN A    127.0.0.3
cocoon.editor.land.    IN A    127.0.0.4
```

The zone is explicit: only the apex and the listed subdomains have A records;
there is no wildcard. All addresses are loopback.

### Query Boundary 🛡️

`Element/Mist/Configuration/Source/ForwardSecurity.rs` documents the boundary.
`Server::Build` upserts exactly one authoritative `editor.land.` handler, so:

| Query                         | Answer                 |
| ----------------------------- | ---------------------- |
| In-zone name with a record    | Authoritative A record |
| In-zone name without a record | `NXDOMAIN`             |
| Out-of-zone name              | `REFUSED`              |
| Zone transfer (AXFR)          | Denied                 |
| DNSSEC                        | Not provided           |

There is no allowlist and no upstream forwarder. The `Resolver::Loopback`
implementation answers `*.editor.land` with `127.0.0.1` and yields no address
for any other name.

### DNSSEC 🔐

[`Mist`][Mist] 🌫️ does not sign the `editor.land` zone: records are plain rdata
and no `RRSIG` or `DNSKEY` is produced.

---

## [`Air`][Air] 🪁: Background Daemon 🖥️

[`Air`][Air] 🪁 is the background daemon sidecar for [**Land**][Land] 🏞️,
providing long-running services that would degrade UI performance if run in the
main process.

### Services 🧩

| Service          | Protocol | Port    | Purpose                                                      |
| ---------------- | -------- | ------- | ------------------------------------------------------------ |
| Update Manager   | `gRPC`   | `50053` | Download, verify, and apply application updates              |
| Indexer          | `gRPC`   | `50053` | File content indexing for text search                        |
| Crypto Service   | `gRPC`   | `50053` | Cryptographic signing, authentication, and secret management |
| Health Monitor   | `gRPC`   | `50053` | System health checks, metrics collection, crash reporting    |
| Asset Downloader | `gRPC`   | `50053` | Background download of extension assets                      |

The [`Air`][Air] 🪁 binary exposes `Start`, `Status`, `Restart`, `Config`,
`Metrics`, `Logs` and `Debug` verbs.
`Element/Air/Configuration/Source/Configuration` loads TOML with schema
validation, env overrides and hot reload;
`Element/Air/Configuration/Source/Logging` adds structured entries, rotation and
sensitive-data filtering. Health checks use `HealthCheckConfig` thresholds (30 s
interval, 100 history records, 3 consecutive failures, 5000 ms response, auto
recovery on, 60 s recovery timeout) and four degradation levels.
`ApplicationState` tracks resource usage and stored limits (including a
10-connection Mountain-client ceiling); `CheckResourceLimits` enforces them only
when called.

### Lifecycle 🔄

```text
Mountain starts
    |
    +---> Binary/Service/AirStart spawns Air detached (optional AirIntegration)
    +---> gRPC connection established on port 50053
    +---> Heartbeat monitoring begins (every 5 seconds)
    +---> Air registers available services
    |
    v
Mountain dispatches background work to Air
    |
    +---> Update check (hourly)
    +---> File indexing (on workspace open)
    +---> Crypto operations (on demand)
    |
    v
Air is non-essential; a spawn or connect failure leaves the workbench
running in degraded mode
```

---

## [`Rest`][Rest] ⛱️: OXC TypeScript Compiler 🚀

[`Rest`][Rest] ⛱️ is a high-performance `TypeScript` compiler built on the `OXC`
(Oxidation Compiler) toolchain, producing `VS Code`-compatible output.

### Compilation Pipeline ⚙️

```text
TypeScript input (.ts, .tsx)
    |
    v
1. OXC Parser (oxc_parser)
    - Produces AST with full location tracking
    - Handles TypeScript syntax, decorators, JSX
    |
    v
2. OXC Semantic Analysis (oxc_semantic)
    - Symbol resolution
    - Type checking (scope and binding only)
    |
    v
3. OXC Transformer (oxc_transformer)
    - Decorator lowering
    - Class field transformations
    - TypeScript to JavaScript conversion
    - Target ES version lowering
    |
    v
4. OXC Code Generator (oxc_codegen)
    - Source map generation
    - Minification (oxc_minifier) [optional]
    |
    v
JavaScript output (.js, .mjs)
```

### Execution Model ⚡

[`Rest`][Rest] ⛱️ runs the `OXC` parser, semantic analysis, transformer and code
generator over each input, with `rayon` fan-out bounded by `REST_WORKERS`.

### CLI Usage 💻

```sh
Rest Compile --Input src --Output lib --Target esnext --SourceMaps
```

[`Rest`][Rest] ⛱️ is integrated into the build pipeline through the
`Maintain Build` CLI. A build selects one shell variant (`--Variant <name>`) or
profile (`--Profile <name>`):

```sh
Maintain Build --Variant Mountain
```

---

## [`SideCar`][SideCar] 🚃: Vendored Runtime Manager 📦

[`SideCar`][SideCar] 🚃 is the platform `Node.js` sidecar download and assembly
Element. It builds three binaries: `Download`, [`SideCar`][SideCar] 🚃 and
`SideCarServe`. It does not depend on [`Mist`][Mist] 🌫️.

### Binary Resolution 🔎

```text
Maintain Build resolves the requested Node version and target triple
    |
    v
SideCar resolves the platform row from Element/SideCar/Cache.json
    |
    +---> Checks Element/SideCar/Cache.json for a cached binary
    |       CACHED: Return cached path
    |       NOT CACHED: Continue
    |
    +---> Downloads from official Node.js source
    |       URL: https://nodejs.org/dist/v{version}/node-v{version}-{platform}.tar.gz
    |
    +---> Verifies SHA256 checksum
    |
    +---> Extracts to the sidecar platform directory
    |
    +---> Records in Cache.json
    |
    v
Mountain build copies the binary to the app bundle
```

### Supported Platforms 📋

| Target Triple             | Platform String | `Node.js` Binary                    |
| ------------------------- | --------------- | ----------------------------------- |
| aarch64-apple-darwin      | darwin-arm64    | node-v{version}-darwin-arm64.tar.gz |
| x86_64-apple-darwin       | darwin-x64      | node-v{version}-darwin-x64.tar.gz   |
| aarch64-unknown-linux-gnu | linux-arm64     | node-v{version}-linux-arm64.tar.gz  |
| x86_64-unknown-linux-gnu  | linux-x64       | node-v{version}-linux-x64.tar.gz    |
| aarch64-pc-windows-msvc   | win-arm64       | node-v{version}-win-arm64.zip       |
| x86_64-pc-windows-msvc    | win-x64         | node-v{version}-win-x64.zip         |

---

## [`Grove`][Grove] 🌳: WASM Extension Host 🧩

[`Grove`][Grove] 🌳 provides an alternative extension host for running
WASM-compiled VS Code extensions in a sandboxed environment using `Wasmtime`.

Its `WASMConfig` exposes memory limit, max execution time, WASI, debug, threads,
host-memory and fuel flags; `MemoryLimits` defaults to 512 MB max / 64 MB
initial, 10 memories, 10 tables and 100 instances, with a 100 ms epoch ticker.
The API tree covers authentication, chat, commands, comments, debug, extensions,
l10n, language, lm, notebooks, SCM, tasks, terminal, testing, webview, window
and workspace namespaces; `l10n` does positional `{n}` substitution and
synthesizes its bundle/uri from `VSCODE_L10N_URI`.

### Architecture 🏗️

```text
Grove Binary
    |
    +---> Wasmtime Runtime
    |       +---> Sandboxed execution (no OS access by default)
    |       +---> WASI interface for controlled I/O
    |       +---> Host function isolation
    |
    +---> gRPC Client (optional)
    |       Connects to Mountain for:
    |       - File system operations
    |       - Configuration access
    |       - Native API calls
    |
    +---> IPC Transport (optional)
    |       Alternative to gRPC for same-process deployment
    |
    +---> WASM Host Functions (optional)
            Extension API functions exposed directly to WASM modules
```

### Status 📊

[`Grove`][Grove] 🌳 builds as its own Element with the `grpc` and `wasm`
features enabled by default (`websocket` is optional). [`Mountain`][Mountain] ⛰️
exposes an optional `grove` feature, and routes with `ExtensionHost=GroveWASM`
select [`Grove`][Grove] 🌳 for WASM-compiled extensions alongside
[`Cocoon`][Cocoon] 🦋.

---

## [`Vine`][Vine] 🌿: gRPC Protocol Definitions 📡

[`Vine`][Vine] 🌿 is the protocol definitions library for all `gRPC`
communication in [**Land**][Land] 🏞️. It owns `Element/Vine/Proto/Vine.proto`
and generates `Rust` stubs (`prost`/`tonic`) consumed by
[`Mountain`][Mountain] ⛰️, [`Air`][Air] 🪁, and any other element that speaks
`gRPC`.

[`Vine`][Vine] 🌿's client policy bounds every connect attempt by the remaining
`ConnectBudget` (30 s total) and the server wraps listeners with
`ConnectionLimit::Limit` (`MaxConnections`, `ConnectionTimeout`), preserving
peer `TcpConnectInfo` through the wrapper; [`Mountain`][Mountain] ⛰️ and
[`Air`][Air] 🪁 adopt the same connection limit and peer-policy rules.

| File                                           | Purpose                                                                                                     |
| ---------------------------------------------- | ----------------------------------------------------------------------------------------------------------- |
| `Element/Vine/Proto/Vine.proto`                | Core service contracts (`MountainService`/`CocoonService`: four generic RPCs each; `RendererService`: five) |
| `Element/Vine/Configuration/Build.rs`          | `prost-build` codegen invocation                                                                            |
| `Element/Vine/Configuration/Source/Library.rs` | Re-exports compiled types for consumers                                                                     |

Protocol evolution is centralised here - adding or changing an RPC updates one
`.proto` file and all consumers rebuild against the new stubs.

`Element/Vine/Proto/Vine.proto` declares four generic RPCs on `MountainService`
and `CocoonService`, and five on `RendererService`
(`Call`/`Notify`/`Cancel`/`OpenStream`/`Watch`). `MainContext` methods travel
through `ProcessMountainRequest` and `OpenChannelFromMountain`. The typed
handler modules under
`Element/Mountain/Configuration/Source/RPC/Cocoon/CocoonService/Handler/` are
reference-only; the only typed handlers with a live caller are
`Initialization::CancelOperation` and `Terminal::ResizeTerminal`.

## Rust Build Configuration 🔧

### Workspace Configuration ⚙️

The `Rust` workspace is defined in `Cargo.toml`:

```toml
[workspace]
exclude = [
	"Dependency/Development/Dependency/napi-rs",
	"Dependency/Development/Dependency/node",
	"Dependency/Development/Dependency/rowan",
	"Dependency/Development/Dependency/rust-analyzer",
	"Dependency/Development/Dependency/tsrs",
	"Dependency/Microsoft/Dependency/Editor/build/win32",
	"Dependency/Microsoft/Dependency/Editor/cli",
	"Dependency/Rolldown/Dependency/Rolldown",
	"Dependency/Tauri",
]
members = [
	"Substrate/Composite",
	# ... 23 Substrate crates
	"Substrate/Tabular",

	"Element/Air",
	"Element/Cache",
	"Element/Common",
	"Element/Echo",
	"Element/Exchange",
	"Element/Grove",
	"Element/Maintain",
	# ... 27 Codegen* and 13 Derive* split leaf crates
	"Element/Maintain/Derive",
	"Element/Maintain/FeatureCore",
	"Element/Maintain/Generator",
	"Element/Maintain/Grammar",
	"Element/Maintain/Intake",
	"Element/Maintain/Knowledge",
	"Element/Maintain/Runtime",
	"Element/Mist",
	"Element/Mountain",
	"Element/Mountain/Lower",
	"Element/Rest",
	"Element/SideCar",
	"Element/Vine",
]
resolver = "3"

[profile.release]
opt-level = 3
lto = false
codegen-units = 1
strip = true
panic = "abort"
overflow-checks = false
```

`Element/Maintain`, `Element/Cache` and `Element/Mountain/Lower` are workspace
members; the retired `Element/Water` archive is a research archive excluded from
this workspace, and the vendored `Dependency/Tauri` tree and the listed
Dependency subprojects are excluded. `Substrate/` contributes the 23 shared
crates plus `Substrate/Factory/Lexeme`.

### Toolchain 🦀

Defined in `rust-toolchain.toml`:

```toml
[toolchain]
channel = "nightly"
components = [
	"rustfmt",
	"clippy",
	"rust-src",
	"rust-analyzer",
	"miri",
	"llvm-tools",
	"rust-docs",
]
targets = [
	"aarch64-apple-darwin",
	"aarch64-apple-ios",
	"aarch64-apple-ios-sim",
	"aarch64-linux-android",
	"armv7-linux-androideabi",
	"i686-linux-android",
	"wasm32-unknown-unknown",
	"x86_64-apple-ios",
	"x86_64-linux-android",
]
```

The `channel` floats on `nightly`; the source carries no dated pin.

### Rust Edition 🦀

All `Rust` crates use edition 2024 (`Rust` nightly), matching the
`[workspace.package]` value in `Cargo.toml`. Individual crates declare the same
edition in their own manifests.

---

## Related Documentation 📋

- [Architecture][ArchitectureDoc] - System architecture overview
- [BuildPipeline][BuildPipelineDoc] - Build pipeline
- [EditorCore][EditorCoreDoc] - Editor workbench and service layer
- [Polyfills][PolyfillsDoc] - Compatibility shims
- [InterComponentProtocol][InterComponentProtocolDoc] - `gRPC` protocol
  specification
- [Building][BuildingDoc] - Build instructions
- [EnvironmentVariables][EnvironmentVariablesDoc] - Complete env var reference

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
[ArchitectureDoc]:
	https://github.com/CodeEditorLand/Land/blob/Current/Documentation/GitHub/Architecture.md
[BuildPipelineDoc]:
	https://github.com/CodeEditorLand/Land/blob/Current/Documentation/GitHub/BuildPipeline.md
[BuildingDoc]:
	https://github.com/CodeEditorLand/Land/blob/Current/Documentation/GitHub/Building.md
[ContainerCarrierAlgebraDoc]:
	https://github.com/CodeEditorLand/Land/blob/Current/Documentation/GitHub/ContainerCarrierAlgebra.md
[EditorCoreDoc]:
	https://github.com/CodeEditorLand/Land/blob/Current/Documentation/GitHub/EditorCore.md
[EnvironmentVariablesDoc]:
	https://github.com/CodeEditorLand/Land/blob/Current/Documentation/GitHub/EnvironmentVariables.md
[InterComponentProtocolDoc]:
	https://github.com/CodeEditorLand/Land/blob/Current/Documentation/GitHub/InterComponentProtocol.md
[PolyfillsDoc]:
	https://github.com/CodeEditorLand/Land/blob/Current/Documentation/GitHub/Polyfills.md
