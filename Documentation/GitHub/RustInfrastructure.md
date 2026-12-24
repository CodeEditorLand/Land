# Rust Infrastructure

> **Current-state note (2026-12-20):** Shared mechanisms live in `Substrate/*`
> (`Hosted`, `Eliminate`, `Projective`, `Store`, `Compositional`,
> `Constructive`, `Lower`, ...); composition lives in `Maintain` (including
> `Maintain::Build::Transaction::Mountain`). `Mountain`'s `Configuration/Build.rs` is a thin
> Tauri hook. Details below are historical where they disagree.

Every `Rust` component in the **Land** system: the abstract common library, the
native backend application, the task scheduler, and all supporting `Rust`
services. These components form the native foundation that the entire editor is
built upon.

---

**Table of Contents**

1. [Component Summary](#component-summary)
2. [Common: Abstract Core Library](#common-abstract-core-library)
3. [Echo: Work-Stealing Task Scheduler](#echo-work-stealing-task-scheduler)
4. [Mountain: Native Backend Application](#mountain-native-backend-application)
5. [Mist: DNS Isolation Server](#mist-dns-isolation-server)
6. [Air: Background Daemon](#air-background-daemon)
7. [Rest: OXC TypeScript Compiler](#rest-oxc-typescript-compiler)
8. [SideCar: Vendored Runtime Manager](#sidecar-vendored-runtime-manager)
9. [Grove: WASM Extension Host](#grove-wasm-extension-host)
10. [Rust Build Configuration](#rust-build-configuration)
11. [Related Documentation](#related-documentation)

---

## Component Summary 📋

| Component  | Crate Type     | Edition | Key Dependencies                                                                     | Role                                                                                               |
| ---------- | -------------- | ------- | ------------------------------------------------------------------------------------ | -------------------------------------------------------------------------------------------------- |
| `Common`   | Library        | 2024    | tauri, async-trait, serde, thiserror                                                 | Abstract trait definitions, `ActionEffect` system, DTOs                                            |
| `Echo`     | Library        | 2024    | tokio, crossbeam-deque, `Common`                                                     | Priority work-stealing task scheduler                                                              |
| `Mountain` | Binary         | 2024    | `Common`, `Echo`, `Mist`, tauri, tonic, portable-pty                                 | Primary `Tauri` application, `gRPC` server                                                         |
| `Mist`     | Library+Binary | 2024    | hickory-server, ring, tokio, `Common`                                                | Local DNS server for `*.editor.land`                                                               |
| `Air`      | Binary         | 2024    | tokio, tonic, reqwest, `Common`, `Mist`                                              | Background daemon (updates, indexing, crypto)                                                      |
| `Rest`     | Binary+Library | 2024    | oxc_allocator, oxc_parser, oxc_transformer, `Common`                                 | `OXC`-based `TypeScript` compiler                                                                  |
| `Exchange` | Binary+Library | 2024    | `Composite`, `Compositional`, `Hosted`, `Store`, anyhow, clap, syn; `Identity` build | Element-agnostic export registry                                                                   |
| `SideCar`  | Library        | 2024    | tokio, reqwest, zip, `Common`, `Mist`                                                | Vendored `Node.js` binary manager                                                                  |
| `Grove`    | Library+Binary | 2024    | `Common`, wasmtime, tonic, clap                                                      | WASM sandbox for WASM-compiled extensions                                                          |
| `Vine`     | Library        | 2024    | tonic-build, prost, prost-types                                                      | `gRPC` protocol definitions (`Vine.proto`); compiled stubs consumed by `Mountain`, `Cocoon`, `Air` |

### Dependency Graph 🗺️

```mermaid
graph TB
    Common[Common<br/>abstract foundation] --> Echo[Echo]
    Common --> Mist[Mist]
    Common --> Rest[Rest]
    Common --> SideCar[SideCar]
    Common --> Grove[Grove]
    Echo --> Mountain[Mountain<br/>Tauri App, gRPC Host]
    Mist --> Mountain
    Rest --> Mountain
    SideCar --> Mountain
    Grove --> Mountain
    Vine[Vine<br/>gRPC proto definitions] --> Mountain
    Vine --> Air
    Mountain --> Air[Air<br/>background daemon, optional]
```

---

## Common: Abstract Core Library 📚

The `Common` crate is the architectural foundation of **Land**'s native backend.
It is a pure abstract library with no concrete implementations -- it defines
what the system can do, not how.

### Trait Architecture 🧩

Every application capability is defined as an async trait:

```rust
#[async_trait]
pub trait FileSystem: Send + Sync {
    async fn read_file(&self, path: &Path) -> Result<Vec<u8>, CommonError>;
    async fn write_file(&self, path: &Path, content: &[u8]) -> Result<(), CommonError>;
    async fn stat(&self, path: &Path) -> Result<FileStat, CommonError>;
    async fn read_dir(&self, path: &Path) -> Result<Vec<DirEntry>, CommonError>;
    async fn create_dir(&self, path: &Path) -> Result<(), CommonError>;
    async fn remove_file(&self, path: &Path) -> Result<(), CommonError>;
    async fn rename(&self, from: &Path, to: &Path) -> Result<(), CommonError>;
    async fn copy(&self, from: &Path, to: &Path) -> Result<(), CommonError>;
    async fn watch(&self, path: &Path) -> Result<FileWatcher, CommonError>;
}
```

### Defined Service Interfaces 🧩

| Trait                 | Domain              | Methods                                                        |
| --------------------- | ------------------- | -------------------------------------------------------------- |
| `FileSystem`          | File operations     | read, write, stat, readdir, mkdir, remove, rename, copy, watch |
| `Configuration`       | Settings management | get, set, has, inspect, onDidChange, keys                      |
| `Terminal`            | PTY management      | create, write, resize, onData, onExit, list                    |
| `Clipboard`           | System clipboard    | read, write, readText, writeText, hasFormat                    |
| `Dialog`              | Native dialogs      | open, save, message, input                                     |
| `Window`              | Window management   | show, focus, maximize, minimize, close, isMaximized            |
| `ExtensionManagement` | Extension lifecycle | scan, install, uninstall, list, getManifest                    |
| `Process`             | Child process       | spawn, kill, onExit, list, exec                                |
| `Storage`             | Key-value storage   | get, set, delete, list, clear, onDidChange                     |
| `SecretStorage`       | OS keychain         | get, set, delete, onDidChange                                  |
| `Search`              | File/text search    | search, findInFile, replace                                    |

### ActionEffect System ⚡

`Common` defines the `ActionEffect` declarative system -- a sealed enum of all
possible effects that the extension host can request:

```rust
pub enum ActionEffect {
    ReadFile { path: PathBuf },
    WriteFile { path: PathBuf, content: Vec<u8> },
    OpenDialog { options: DialogOptions },
    ExecuteCommand { command: String, args: Vec<String> },
    CreateTerminal { name: String, shell_path: Option<PathBuf> },
    // ... 80+ effect variants
}
```

Effects flow: **Cocoon (extension host)** --`gRPC`--> **Mountain** --execute-->
**result** --`gRPC`--> **Cocoon**

This allows extensions to request native operations without knowing whether the
implementation runs in `Rust`, `Node.js`, or `WASM`.

### Data Transfer Objects 📦

`Common` defines DTOs shared across all components:

| DTO                   | Fields                                                  | Used By                        |
| --------------------- | ------------------------------------------------------- | ------------------------------ |
| `InitData`            | Workspace info, extension manifests, configuration      | `Mountain` -> `Cocoon` startup |
| `FileStat`            | path, type (file/dir/symlink), size, mtime, permissions | All file operations            |
| `TerminalOptions`     | name, shellPath, cwd, env, cols, rows                   | Terminal creation              |
| `ExtensionManifest`   | id, version, publisher, activationEvents, contributes   | Extension management           |
| `ConfigurationTarget` | Global, Workspace, WorkspaceFolder                      | Configuration operations       |
| `SearchOptions`       | pattern, include, exclude, maxResults, contextLines     | Search operations              |

### CommonError 🔬

A unified error type covering all failure modes:

```rust
pub enum CommonError {
    NotFound(String),
    PermissionDenied(String),
    IOError(std::io::Error),
    ParseError(String),
    ProtocolError(String),
    Timeout(String),
    Unsupported(String),
    Internal(String),
}
```

---

## Echo: Work-Stealing Task Scheduler ⚡

`Echo` is a bounded work-stealing task scheduler designed as the core execution
engine for `Mountain`'s async workloads.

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

### Usage in Mountain 💻

```rust
// Mountain uses Echo for all async work
let scheduler = Echo::new()
    .with_worker_count(num_cpus::get())
    .build();

// High-priority: user-facing operations
scheduler.spawn_high(handle_user_input()).await;

// Normal: file operations
scheduler.spawn(read_file(path)).await;

// Low: background indexing
scheduler.spawn_low(index_workspace(workspace)).await;
```

---

## Mountain: Native Backend Application 🏔️

`Mountain` is the primary `Tauri` application that serves as the native backend.
It implements all traits from `Common`, hosts the `gRPC` server, manages
application state, and orchestrates sidecar processes.

### Module Architecture 🏗️

```text
Element/Mountain/Configuration/Source/
    +-- Binary/
    |   +-- Main/
    |       +-- Entry.rs        - Application entry point (fn main)
    |       +-- Setup.rs        - Tauri Builder setup hook
    |       +-- EventLoop.rs    - Tauri event loop integration
    |
    +-- Environment/
    |   +-- Rs/
    |       +-- Config.rs       - Configuration loading and initialization
    |       +-- Environment.rs   - MountainEnvironment implementing Common traits
    |
    +-- AppState.rs             - Central application state struct
    +-- AppRuntime.rs           - Effect execution engine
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
    |   +-- AirManagement.rs    - Air sidecar lifecycle
    |   +-- InitializationData.rs - Startup payload construction
    |
    +-- Handler/ (Tauri commands)
    |   +-- Commands/           - Tauri command registrations
    |   +-- Events/             - Tauri event emitters
    |
    +-- ExtensionManagement/   - Extension scanning and lifecycle
    +-- LandFixTier.rs         - Runtime tier banner
    +-- LandFixSystem/         - Structured diagnostics
```

### Application Startup 🚀

```mermaid
sequenceDiagram
    participant Main as fn main
    participant Builder as Tauri::Builder
    participant Setup as .setup hook
    participant AppState as AppState
    participant Env as MountainEnvironment
    participant Runtime as AppRuntime
    participant Background as Background task
    participant Config as Configuration
    participant Ext as ExtensionManagement
    participant Vine as Vine gRPC Server
    participant Cocoon as Cocoon sidecar

    Main->>Builder: Tauri::Builder::default()
    Builder->>Setup: .setup()
    Setup->>AppState: Create AppState
    Setup->>Env: Create MountainEnvironment (implements Common traits)
    Setup->>Runtime: Create AppRuntime (wrapping Echo)
    Setup->>Background: Spawn tokio background task
    Background->>Config: 1. InitializeConfiguration()
    Config-->>AppState: Settings loaded
    Background->>Ext: 2. ExtensionManagement::scan()
    Ext-->>AppState: Extension registry populated
    Background->>Vine: 3. Vine::server::Initialize()
    Vine-->>Background: gRPC server on port 50051
    Background->>Cocoon: 4. InitializeCocoon()
    Cocoon->>Cocoon: Spawn node bootstrap-fork.js
    Cocoon-->>Background: $initialHandshake notification
    Background->>Cocoon: Send initExtensionHost with InitData
    Cocoon-->>Background: Extension host initialized
    Background-->>Main: System ready for user interaction
```

### Tauri Command Registration 💻

`Mountain` registers `Tauri` commands in `Handler/Commands/`. Each command maps
to a `Rust` function that:

1. Receives typed parameters from the `Tauri` invoke JSON
2. Performs the operation using `Common` trait implementations
3. Returns a typed result (or error)

```rust
#[tauri::command]
async fn read_file(path: String, state: State<'_, AppState>) -> Result<Vec<u8>, String> {
    let fs = state.file_system();
    fs.read_file(Path::new(&path)).await.map_err(|e| e.to_string())
}
```

### Process Management ⚙️

`ProcessManagement/` handles the lifecycle of sidecar processes:

**Cocoon Management:**

- Constructs the sidecar environment (`PATH`, `VSCODE_PARENT_PID`, tier env
  vars)
- Spawns `Node.js` with `bootstrap-fork.js` entry point
- Monitors process health (heartbeat via `gRPC`)
- Restarts on crash (configurable max restart count)
- Sends `SIGTERM` on application shutdown

**Air Management:**

- Spawns the `Air` binary as a persistent background process
- Connects via `gRPC` on port `50053`
- Monitors health and resource usage
- Coordinates update downloads and verification

### Extension Scanner Cache 📦

Extension scanning is a two-path process that avoids the ~1200 ms cold-disk scan
on every boot:

| File                                                                      | Role                                                                                    |
| ------------------------------------------------------------------------- | --------------------------------------------------------------------------------------- |
| `ApplicationState/Internal/ExtensionScanner/LoadFromCache.rs`             | Reads `extensions.manifest.json` pre-baked at build time; returns descriptors in <50 ms |
| `ApplicationState/Internal/ExtensionScanner/ScanAndPopulateExtensions.rs` | Tries cache first; falls back to live scan using `join_all` parallel directory walks    |

**Cache pre-bake:** `Maintain/Build/Manifest/PreBake.ts` ran from
`tauri.conf.json` `beforeBundleCommand` and wrote a single JSON blob
(`extensions.manifest.json`) covering all bundled extension roots. Running from
`beforeBundleCommand` ensured the cache was produced in all build paths, not
only via `Maintain Build`.

> [!IMPORTANT]
>
> On `Current`, `Maintain/Build/Manifest/PreBake.ts` was removed in commit
> `05dae21d6`, and `beforeBundleCommand` in `Element/Mountain/tauri.conf.json`
> is now empty. The cache readers
> `ApplicationState/Internal/ExtensionScanner/LoadFromCache.rs` and
> `ApplicationState/Internal/ExtensionScanner/ScanAndPopulateExtensions.rs`
> remain in the tree and still name the former script in their comments. When an
> `extensions.manifest.json` blob is present it is loaded; otherwise the scanner
> falls through to the live parallel scan described above.

**Cache freshness:** Dev-binary caches expire after 24 hours; bundled (`.app`)
caches skip the staleness check entirely - they were written at build time and
are always consistent with the bundled extensions.

**User extension supplement:** On a cache hit, `ScanAndPopulateExtensions`
additionally live-scans user-writable paths (`~/.fiddee/extensions`,
`~/.land/extensions`) so VSIX-installed extensions are not hidden by the
pre-bake. Found entries overwrite same-ID cache entries, matching VS Code
semantics where an installed VSIX shadows a built-in of the same identifier.

**Per-TypeFilter cache:** `ExtensionsGetInstalled.rs` uses a per-TypeFilter
`OnceLock` so repeated calls for the same filter type are served from an
in-process cache after the first resolution.

### Encryption Provider 🔑

Mountain implements VS Code's `EncryptionMainService` contract via three files
in `IPC/WindServiceHandlers/Encryption/`:

| File         | IPC method           | Purpose                                                                                                                                                                                                                                          |
| ------------ | -------------------- | ------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------ |
| `Key.rs`     | (shared)             | Derives a machine-stable 256-bit key: `SHA-256("Land-Encryption-v1" ++ machine_UUID)` via `ring`. Cached in a process-wide `OnceLock`. Reads hardware UUID from `ioreg` (macOS), `/etc/machine-id` (Linux), or Registry `MachineGuid` (Windows). |
| `Encrypt.rs` | `encryption:encrypt` | AES-256-GCM encryption. Generates a 12-byte random nonce per call; returns `base64(<nonce><ciphertext+tag>)`.                                                                                                                                    |
| `Decrypt.rs` | `encryption:decrypt` | Reverses encrypt: base64-decode, split nonce, AES-256-GCM open. Returns empty string on corrupt input rather than crashing.                                                                                                                      |

Used by `Cocoon`'s `context.secrets` API so extension credentials and auth
tokens are stored encrypted at rest on the host filesystem.

### Boot Performance ⚡

Key optimizations applied to Mountain's startup path:

| Optimization                      | Before           | After                                 |
| --------------------------------- | ---------------- | ------------------------------------- |
| Extension scan (bundled build)    | ~1200 ms         | <50 ms                                |
| Extension scan (live fallback)    | sequential scan  | parallel `join_all`                   |
| Boot-path polling loops (8 files) | `sleep` loops    | `tokio::sync::Notify` / channel-drain |
| Storage writes (debounced 100 ms) | 50+ per session  | 1 disk write                          |
| Nonce generation (`SystemTime`)   | syscall per call | atomic counter                        |

All eight boot-path `sleep` loops were replaced with `tokio::sync::Notify` or
channel-drain patterns: `ExtensionsGetInstalled`, `WaitForClientConnection`,
`LifecycleWhenPhase`, `DecorationTypeLifecycle`, `ProgressReport`,
`RegisterCommand`, `EnqueueTreeViewEmit`, and the menubar debounce in
`WindServiceHandlers`.

---

## Mist: DNS Isolation Server 🌐

`Mist` runs a local Hickory DNS server authoritative for the `editor.land` zone.
It provides network isolation for sidecar processes.

### DNS Zone Configuration 🌐

`Element/Mist/Configuration/Source/Zone.rs` builds the records for the `editor.land` zone:

```dns
editor.land.           IN SOA  ns1.editor.land. hostmaster.editor.land. (
    2025010100 ; serial
    86400      ; refresh
    7200       ; retry
    604800     ; expire
    3600       ; minimum TTL
)
editor.land.           IN NS   ns1.editor.land.
ns1.editor.land.       IN A    127.0.0.1
editor.editor.land.    IN A    127.0.0.1
www.editor.land.       IN A    127.0.0.2
localhost.editor.land. IN A    127.0.0.3
sidecar.editor.land.   IN A    127.0.0.4
cocoon.editor.land.    IN A    127.0.0.5
```

All records point into the `127.0.0.0/8` loopback block, so sidecar processes
resolve these names only to the local host. There is no wildcard `*.editor.land`
record; the five listed subdomains and the apex are explicit.

### Forward Allowlisting 🛡️

`Element/Mist/Configuration/Source/ForwardSecurity.rs` supplies the default forward allowlist.
Queries for names inside `editor.land` are answered by the local zone; other
names pass through this allowlist.

| Domain               | Purpose             | Status                |
| -------------------- | ------------------- | --------------------- |
| `update.editor.land` | Application updates | Forwarded to upstream |
| All other domains    | Any other purpose   | Return `REFUSED`      |

The shipped allowlist authorizes one forwarded domain. A query for any other
external name is refused rather than answered with `NXDOMAIN`.

### DNSSEC 🔐

`Mist` supports DNSSEC with ECDSA P-256 signing for the `editor.land` zone.
Signing keys are produced on first run and cached in the application data
directory.

---

## Air: Background Daemon 🖥️

`Air` is the background daemon sidecar for **Land**, providing long-running
services that would degrade UI performance if run in the main process.

### Services 🧩

| Service          | Protocol | Port    | Purpose                                                      |
| ---------------- | -------- | ------- | ------------------------------------------------------------ |
| Update Manager   | `gRPC`   | `50053` | Download, verify, and apply application updates              |
| Indexer          | `gRPC`   | `50053` | File content indexing for text search                        |
| Crypto Service   | `gRPC`   | `50053` | Cryptographic signing, authentication, and secret management |
| Health Monitor   | `gRPC`   | `50053` | System health checks, metrics collection, crash reporting    |
| Asset Downloader | `gRPC`   | `50053` | Background download of extension assets                      |

The `Air` binary exposes `Start`, `Status`, `Restart`, `Config`, `Metrics`,
`Logs` and `Debug` verbs. `Configuration/` loads TOML with schema validation,
env overrides and hot reload; `Logging/` adds structured entries, rotation and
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
    +---> AirManagement spawns Air binary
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
Mountain shuts down
    |
    +---> SIGTERM sent to Air
    +---> Graceful shutdown (5 second timeout)
    +---> Force kill if not exited
```

---

## Rest: OXC TypeScript Compiler 🚀

`Rest` is a high-performance `TypeScript` compiler built on the `OXC` (Oxidation
Compiler) toolchain. It replaces `esbuild`'s `TypeScript` loader with a
`Rust`-powered alternative.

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

### Performance ⚡

| Operation                    | esbuild | Rest (OXC) | Improvement |
| ---------------------------- | ------- | ---------- | ----------- |
| Parse + transform 1000 files | 2.4s    | 0.9s       | 2.7x        |
| Full bundle (100K LOC)       | 1.8s    | 0.7s       | 2.6x        |
| Minified bundle              | 3.1s    | 1.3s       | 2.4x        |

### CLI Usage 💻

```sh
rest --entry src/index.ts \
	--out-dir dist/ \
	--sourcemap \
	--target es2022
```

`Rest` is integrated into the build pipeline via the `debug-electron-rest`
profile:

```sh
Maintain Build --Profile debug-electron-rest
```

---

## SideCar: Vendored Runtime Manager 📦

`SideCar` manages pre-compiled native dependency binaries. Currently handles
`Node.js` runtime binaries for each target platform.

### Binary Resolution 🔎

```text
Maintain Build reads NodeVersion and NodePlatform from .env.Land
    |
    v
SideCar::resolve()
    |
    +---> Checks SideCar/Cache.json for cached binary
    |       CACHED: Return cached path
    |       NOT CACHED: Continue
    |
    +---> Downloads from official Node.js source
    |       URL: https://nodejs.org/dist/v{version}/node-v{version}-{platform}.tar.gz
    |
    +---> Verifies SHA256 checksum
    |
    +---> Extracts to SideCar/{platform}/node
    |
    +---> Records in Cache.json
    |
    v
Mountain build copies binary to app bundle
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

## Grove: WASM Extension Host 🧩

`Grove` provides an alternative extension host for running WASM-compiled VS Code
extensions in a sandboxed environment using `WASMtime`.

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
    +---> WASMtime Runtime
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

`Grove` is integrated as an optional build feature (`--features grove`). It is
not enabled by default. When activated, it provides parallel extension hosting
alongside `Cocoon` for WASM-compiled extensions.

---

## Vine: gRPC Protocol Definitions 📡

`Vine` is the protocol definitions library for all `gRPC` communication in
**Land**. It owns `Vine.proto` and generates `Rust` stubs (`prost`/`tonic`)
consumed by `Mountain`, `Air`, and any other element that speaks `gRPC`.

Vine's client policy bounds every connect attempt by the remaining
`ConnectBudget` (30 s total) and the server wraps listeners with
`ConnectionLimit::Limit` (`MaxConnections`, `ConnectionTimeout`), preserving
peer `TcpConnectInfo` through the wrapper; Mountain and Air adopt the same
connection limit and peer-policy rules.

| File                                           | Purpose                                                                                                     |
| ---------------------------------------------- | ----------------------------------------------------------------------------------------------------------- |
| `Element/Vine/Proto/Vine.proto`                | Core service contracts (`MountainService`/`CocoonService`: four generic RPCs each; `RendererService`: five) |
| `Element/Vine/Configuration/Build.rs`          | `prost-build` codegen invocation                                                                            |
| `Element/Vine/Configuration/Source/Library.rs` | Re-exports compiled types for consumers                                                                     |

Protocol evolution is centralised here - adding or changing an RPC updates one
`.proto` file and all consumers rebuild against the new stubs.

The per-method typed RPCs were retired once the generated `MainContext` table
covered every `MainThread*` surface: `MountainService` and `CocoonService` now
expose only the four generic RPCs each, and `RendererService` exposes the five
generic renderer RPCs (`Call`/`Notify`/`Cancel`/`OpenStream`/`Watch`). The typed
handler modules under `Element/Mountain/Configuration/Source/RPC/Cocoon/CocoonService/`
are legacy reference only (the only typed handlers with a live caller are
`Initialization::CancelOperation` and `Terminal::ResizeTerminal`).

## Rust Build Configuration 🔧

### Workspace Configuration ⚙️

The `Rust` workspace is defined in `Cargo.toml`:

```toml
[workspace]
exclude = [
	"Dependency/Microsoft/Dependency/Editor/cli",
	"Dependency/Microsoft/Dependency/Editor/build/win32",
	"Element/Document",
	"Dependency/Tauri",
]
members = [
	"Element/Common",
	"Element/Echo",
	"Element/Exchange",
	"Element/Maintain",
	"Element/Mountain",
	"Element/Air",
	"Element/Cache",
	"Element/Grove",
	"Element/Mist",
	"Element/Rest",
	"Element/SideCar",
	"Element/Vine",
]
resolver = "2"

[profile.release]
opt-level = 3
lto = true
codegen-units = 1
strip = true
panic = "abort"
overflow-checks = false
```

`Element/Maintain` and `Element/Cache` are workspace members in the source;
`Element/Document` and the vendored `Dependency/Tauri` tree are excluded.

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

- [Architecture](Architecture.md) - System architecture overview
- [BuildPipeline](BuildPipeline.md) - Build pipeline
- [EditorCore](EditorCore.md) - Editor workbench and service layer
- [Polyfills](Polyfills.md) - Compatibility shims
- [InterComponentProtocol](InterComponentProtocol.md) - `gRPC` protocol
  specification
- [Building](Building.md) - Build instructions
- [EnvironmentVariables](EnvironmentVariables.md) - Complete env var reference

---

**Project Maintainers:** Source Open
([Source/Open@Editor.Land](mailto:Source/Open@Editor.Land)) |
[GitHub Repository](https://github.com/CodeEditorLand/Land) |
[Report an Issue](https://github.com/CodeEditorLand/Land/issues)
