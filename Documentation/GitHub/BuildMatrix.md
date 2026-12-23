# Build Matrix & Environment Variables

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
> - **Sky**: 10 shells, one shared `CSP.ts`, `SkyBridge` with 182 `sky://`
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

Every build configuration variant, environment variable, and how they propagate
across all Elements in the `Land` monorepo.

---

## Build Variant Profiles 📦

`Land` ships multiple build profiles that gate features, performance tiers, and
runtime behavior at compile time:

- Each profile combines a set of `.env.Land*` files.
- The `.env.Land*` files are read by every Element's build system.

| Profile                     | Files Loaded                                                | Purpose                                     |
| --------------------------- | ----------------------------------------------------------- | ------------------------------------------- |
| `Development`               | `.env.Land`                                                 | Default local development                   |
| `Development + Bundled`     | `.env.Land` + `.env.Land.Bundled`                           | Development with pre-compiled workbench     |
| `Development + Extensions`  | `.env.Land` + `.env.Land.Extensions`                        | Development with extension installation     |
| `Development + Node`        | `.env.Land` + `.env.Land.Node`                              | Development with specific `Node.js` version |
| `Development + PostHog`     | `.env.Land` + `.env.Land.PostHog`                           | Development with telemetry enabled          |
| `Development + Diagnostics` | `.env.Land` + `.env.Land.Diagnostics`                       | Development with debug tracing              |
| `Production`                | `.env.Land.Production`                                      | Production build (all tiers locked down)    |
| `Production + Bundled`      | `.env.Land.Production` + `.env.Land.Production.Bundled`     | Production with bundled workbench           |
| `Production + Extensions`   | `.env.Land.Production` + `.env.Land.Production.Extensions`  | Production with extension skip/mute         |
| `Production + Node`         | `.env.Land.Production` + `.env.Land.Production.Node`        | Production with specific `Node.js` version  |
| `Production + PostHog`      | `.env.Land.Production` + `.env.Land.Production.PostHog`     | Production with telemetry                   |
| `Production + Diagnostics`  | `.env.Land.Production` + `.env.Land.Production.Diagnostics` | Production with `Trace` / `Record`          |

- Each Element consumer reads from the same `.env.Land*` files.
- If a tier flag flips, every Element picks up the change through its own build
  system.
- The canonical route record has **39 build profiles** mapped onto **23 Mountain
  presets** (`Mountain/Configuration/Source/Route.rs` `PROFILES` / `PRESETS`,
  mirrored by Vine and Cocoon); the rows above are representative env-file
  combinations, not the full profile list.
- `PostHog` rows are historical: `PostHog` is decommissioned and telemetry is
  `OTLP`-only, dev opt-in.

| Element    | Language         | Build System            | How It Reads Env Vars                                                      |
| ---------- | ---------------- | ----------------------- | -------------------------------------------------------------------------- |
| `Mountain` | `Rust`           | `build.rs` + `Cargo`    | `rustc-env` + `--cfg` feature flags                                        |
| `Common`   | `Rust`           | `build.rs` + `Cargo`    | `rustc-env` + `--cfg` feature flags                                        |
| `Echo`     | `Rust`           | `build.rs` + `Cargo`    | `rustc-env` + `--cfg` feature flags                                        |
| `Grove`    | `Rust`           | `build.rs` + `Cargo`    | `rustc-env` + `--cfg` feature flags                                        |
| `Maintain` | `Rust`           | `build.rs` + `Cargo`    | `rustc-env` + `--cfg` feature flags                                        |
| `Mist`     | `Rust`           | `Cargo`                 | `rustc-env` + `--cfg` feature flags                                        |
| `Rest`     | `Rust`           | `build.rs` + `Cargo`    | `rustc-env` + `--cfg` feature flags                                        |
| `SideCar`  | `Rust`           | `build.rs` + `Cargo`    | `rustc-env` + `--cfg` feature flags                                        |
| `Exchange` | `Rust`           | `build.rs` + `Cargo`    | `Identity` build: `rustc-env` `LAND_BUILD_IDENTITY`, no tier env           |
| `Air`      | `Rust`           | `Cargo`                 | `rustc-env` + `--cfg` feature flags                                        |
| `Vine`     | `Proto` + `Rust` | `prost-build` + `Cargo` | Port numbers baked into the stubs produced by `prost-build` via `build.rs` |
| `Cocoon`   | `TypeScript`     | `ESBuild`               | `define` substitution in `Bootstrap`                                       |
| `Wind`     | `TypeScript`     | `Vite`                  | `import.meta.env` resolution                                               |
| `Sky`      | `TypeScript`     | `Astro` + `Vite`        | Runtime `__LandTiers` injection                                            |
| `Worker`   | `TypeScript`     | `ESBuild`               | `define` substitution                                                      |

### Environment Variable Propagation 📊

The `.env.Land*` files feed every Element through its build system:

```mermaid
graph TB
    Env[".env.Land* files"] --> Build["Build scripts"]
    Build --> Rust["Rust Elements<br/>build.rs + --cfg"]
    Build --> TS["TypeScript Elements<br/>define / import.meta.env"]
    Build --> Proto["Vine<br/>prost-build"]
    Rust --> Mountain["Mountain"]
    Rust --> Common["Common"]
    Rust --> Rest["Rest"]
    TS --> Cocoon["Cocoon"]
    TS --> Wind["Wind"]
    TS --> Sky["Sky"]
```

---

## Environment Variables Reference ⚙️

Variables are grouped by domain:

- Product identity
- Network
- Transport
- File system and search
- `VS Code` API surface
- Lifecycle and concurrency
- Telemetry
- Build shim
- Subsystem routing tiers

### Product Identity ⚙️

- Define the application name, version, and identity.
- Shared across all Elements as the single source of truth for product metadata.

| Variable                       | Default          | Description                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                      |
| :----------------------------- | :--------------- | :----------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- |
| `ProductApplicationName`       | `fiddee`         |                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                  |
| `ProductCommit`                | `dev`            |                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                  |
| `ProductDataFolderName`        | `.fiddee`        |                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                  |
| `ProductEmbedderIdentifier`    | `fiddee-desktop` |                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                  |
| `ProductFlavor`                | `IWTNMMMMMM`     |                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                  |
| `ProductNameLong`              | `FIDDEE`         |                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                  |
| `ProductNameShort`             | `FIDDEE`         |                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                  |
| `ProductQuality`               | `development`    |                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                  |
| `ProductServerApplicationName` | `fiddee-server`  |                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                  |
| `ProductUrlProtocol`           | `fiddee`         |                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                  |
| `ProductVersion`               | `1.118.0`        | `Land` version and tier-gating flags. Single source of truth consumed by every Element: `Mountain`'s `build.rs` (`Rust` feature activation + `rustc-env` exposure), `Cocoon`'s `Bootstrap` (`esbuild` `define` substitution), `Wind`'s `vite.config.ts` (`import.meta.env` resolution), `Sky`'s `astro.config.ts` (runtime `__LandTiers` injection). When a tier value changes in `.env.Land`, every Element picks it up through its own build system. See: [TierGatedImplementationSelection.md](Workflow/TierGatedImplementationSelection.md) for the full cross-Element propagation workflow. |

### Network 🌐

- Port bindings for `Mountain` and `Cocoon` `gRPC` servers.
- Override to run multiple concurrent sessions.

| Variable              | Default | Description                                    |
| :-------------------- | :------ | :--------------------------------------------- |
| `NetworkCocoonPort`   | `50052` |                                                |
| `NetworkMountainPort` | `50051` | Network ports (override for parallel sessions) |

### Transport 🌐

Tier flags that gate how Elements communicate with each other.

| Variable                  | Default      | Description                                                                                                                                                                                                                                    |
| :------------------------ | :----------- | :--------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- |
| `TierHTTPProxy`           | `HandRolled` |                                                                                                                                                                                                                                                |
| `TierIPC`                 | `Mountain`   | IPC routing tier for `Wind` `TauriMainProcessService`. `Mountain` = all calls to native backend; `NodeDeferred` = `Mountain` first, `Cocoon` fallback on miss; `Node` = all calls to `Cocoon` `Node.js`. Runtime switch - no rebuild required. |
| `TierLogger`              | `Standard`   |                                                                                                                                                                                                                                                |
| `TierRemoteProcedureCall` | `gRPC`       | Transport + communication                                                                                                                                                                                                                      |
| `TierSchemeAssets`        | `FileSystem` |                                                                                                                                                                                                                                                |

### File System & Search 🧩

Tier flags controlling native file operations, search, and watchers.

| Variable          | Default      | Description                                                                                                                                                                                                                                                                                                                                                                                                                                                   |
| :---------------- | :----------- | :------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------ |
| `TierFileSystem`  | `Layer2`     | File system + search                                                                                                                                                                                                                                                                                                                                                                                                                                          |
| `TierFileWatcher` | `Layer4`     | `Layer4` forwards `createFileSystemWatcher` to `Mountain`'s native `notify`-crate backend in `Environment/FileWatcherProvider.rs` (`FSEvents` / `inotify` / `ReadDirectoryChangesW`, per-handle debounce, glob-to-regex filter). `Stub` drops every watch registration and blinds `TypeScript` / `ESLint` / `Tailwind` (and every other `LSP`-driven) extension to disk mutations. Keep `Layer4` as the default; flip to `Stub` only for isolation debugging. |
| `TierFindFiles`   | `Layer3`     |                                                                                                                                                                                                                                                                                                                                                                                                                                                               |
| `TierGlob`        | `JavaScript` |                                                                                                                                                                                                                                                                                                                                                                                                                                                               |

### `VS Code` API Surface 🔐

Tier flags gating `VS Code` API compatibility layers.

| Variable             | Default  | Description           |
| :------------------- | :------- | :-------------------- |
| `TierClipboard`      | `Layer3` |                       |
| `TierConfiguration`  | `Cache`  | `VS Code` API surface |
| `TierDiagnostics`    | `Full`   |                       |
| `TierDocumentMirror` | `Full`   |                       |
| `TierOpenExternal`   | `Layer3` |                       |

### Lifecycle & Concurrency 🚀

Tier flags controlling extension activation strategy and module caching.

| Variable                  | Default      | Description             |
| :------------------------ | :----------- | :---------------------- |
| `TierExtensionActivation` | `Parallel8`  | Lifecycle + concurrency |
| `TierExtensionScan`       | `Sequential` |                         |
| `TierModuleCache`         | `Simple`     |                         |

### Telemetry 📈

Telemetry mode selection.

| Variable        | Default       | Description |
| :-------------- | :------------ | :---------- |
| `TierTelemetry` | `Synchronous` | Telemetry   |

### Build-Shim 📦

Variables exported by build scripts (not stored in `.env` files).

| Variable        | Default            | Description                                                                                                                                                                                                                            |
| :-------------- | :----------------- | :------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- |
| `BundleLevel`   | `debug`            | Passed to `Maintain Script Sign` to select the `Tauri` output directory (`Target/debug/` or `Target/release/`). Set to `debug` by the debug build and `release` by the release build. Also sets the ad-hoc re-sign identity correctly. |
| `CopyToDesktop` | _(unset)_          | When set to any non-empty value, copies the signed `.app` to `~/Desktop` after signing. Convenience shortcut for quick `Finder` launch.                                                                                                |
| `MountainDir`   | `Element/Mountain` | Override the `Mountain` element root. Used by `Maintain Script Sign` to locate `Entitlements.plist` and the `Tauri` bundle output directory.                                                                                           |

> - After `tauri build`, `Maintain Script Sign` re-signs the `.app` bundle with
>   `xattr -cr` + `codesign`.
> - This step runs automatically via
>   `BundleLevel=debug Element/Maintain/Target/release/Maintain Script Sign` at
>   the end of `Maintain Build` (and the release equivalent).
> - It is also triggered by `beforeBundleCommand` hooks in `tauri.conf.json` for
>   production builds.

### Subsystem Routing Tiers 🧩

Per-subsystem routing tiers from `.env.Land.Sample`. Each value names where the
dispatch arms for that IPC subsystem run. The full variable catalog is in
[EnvironmentVariables.md](EnvironmentVariables.md).

| Variable                    | Default    | Source file        |
| :-------------------------- | :--------- | :----------------- |
| `TierTerminal`              | `Mountain` | `.env.Land.Sample` |
| `TierSCM`                   | `Mountain` | `.env.Land.Sample` |
| `TierDebug`                 | `Mountain` | `.env.Land.Sample` |
| `TierLanguageFeatures`      | `Mountain` | `.env.Land.Sample` |
| `TierSearch`                | `Mountain` | `.env.Land.Sample` |
| `TierOutputChannel`         | `Mountain` | `.env.Land.Sample` |
| `TierNativeHost`            | `Mountain` | `.env.Land.Sample` |
| `TierTreeView`              | `Mountain` | `.env.Land.Sample` |
| `TierStorage`               | `Mountain` | `.env.Land.Sample` |
| `TierModel`                 | `Mountain` | `.env.Land.Sample` |
| `TierTasks`                 | `Node`     | `.env.Land.Sample` |
| `TierAuth`                  | `Node`     | `.env.Land.Sample` |
| `TierEncryption`            | `Mountain` | `.env.Land.Sample` |
| `TierExtensionHost`         | `Process`  | `.env.Land.Sample` |
| `TierWebSocket`             | `Disabled` | `.env.Land.Sample` |
| `TierCommandEventBroadcast` | `Off`      | `.env.Land.Sample` |

---

## File Mapping 🗺️

Which `.env.Land*` file each variable originates from:

- `Core` = `.env.Land.Sample`
- `Production` = `.env.Land.Production`
- `Bundled` = `.env.Land.Bundled.Sample`
- `Extensions` = `.env.Land.Extensions.Sample`
- `Node` = `.env.Land.Node.Sample`
- `PostHog` = `.env.Land.PostHog.Sample`
- `Diagnostics` = `.env.Land.Diagnostics.Sample`
- `Production.*` tokens map to the corresponding `.env.Land.Production.*` files.
- `BundleLevel`, `CopyToDesktop`, and `MountainDir` are exported by build
  scripts; full details are in
  [EnvironmentVariables.md](EnvironmentVariables.md).
- The subsystem `Tier*` variables listed under Subsystem Routing Tiers originate
  from `Core` (`.env.Land.Sample`).

| Variable                       | Files                                                     |
| :----------------------------- | :-------------------------------------------------------- |
| `Ask`                          | `PostHog`, `Production.PostHog`                           |
| `Authorize`                    | `Production.PostHog`                                      |
| `Batch`                        | `PostHog`, `Production.PostHog`                           |
| `Beam`                         | `Production.PostHog`                                      |
| `Boot`                         | `Bundled`, `Production.Bundled`                           |
| `BundleLevel`                  | `Build-Shim` (exported by the debug and release builds)   |
| `Brand`                        | `PostHog`, `Production.PostHog`                           |
| `Buffer`                       | `PostHog`, `Production.PostHog`                           |
| `Cap`                          | `PostHog`, `Production.PostHog`                           |
| `Capture`                      | `PostHog`, `Production.PostHog`                           |
| `Disable`                      | `Production.Diagnostics`                                  |
| `Install`                      | `Extensions`, `Production.Extensions`                     |
| `Mute`                         | `Production.Extensions`                                   |
| `NetworkCocoonPort`            | `Core`, `Production`                                      |
| `NetworkMountainPort`          | `Core`, `Production`                                      |
| `OTLPEnabled`                  | `PostHog`, `Production.PostHog`                           |
| `OTLPEndpoint`                 | `PostHog`, `Production.PostHog`                           |
| `Pack`                         | `Bundled`, `Production.Bundled`                           |
| `ProductApplicationName`       | `Core`, `Production`                                      |
| `ProductCommit`                | `Core`, `Production`                                      |
| `ProductDataFolderName`        | `Core`, `Production`                                      |
| `ProductEmbedderIdentifier`    | `Core`, `Production`                                      |
| `ProductFlavor`                | `Core`, `Production`                                      |
| `ProductNameLong`              | `Core`, `Production`                                      |
| `ProductNameShort`             | `Core`, `Production`                                      |
| `ProductQuality`               | `Core`, `Production`                                      |
| `ProductServerApplicationName` | `Core`, `Production`                                      |
| `ProductUrlProtocol`           | `Core`, `Production`                                      |
| `ProductVersion`               | `Core`, `Production`                                      |
| `Record`                       | `PostHog`, `Production.Diagnostics`, `Production.PostHog` |
| `Replay`                       | `PostHog`, `Production.PostHog`                           |
| `Report`                       | `PostHog`, `Production.PostHog`                           |
| `Require`                      | `Node`, `Production.Node`                                 |
| `Skip`                         | `Production.Extensions`                                   |
| `Throttle`                     | `PostHog`, `Production.PostHog`                           |
| `TierClipboard`                | `Core`, `Production`                                      |
| `TierConfiguration`            | `Core`, `Production`                                      |
| `TierDiagnostics`              | `Core`, `Production`                                      |
| `TierDocumentMirror`           | `Core`, `Production`                                      |
| `TierExtensionActivation`      | `Core`, `Production`                                      |
| `TierExtensionScan`            | `Core`, `Production`                                      |
| `TierFileSystem`               | `Core`, `Production`                                      |
| `TierFileWatcher`              | `Core`, `Production`                                      |
| `TierFindFiles`                | `Core`, `Production`                                      |
| `TierGlob`                     | `Core`, `Production`                                      |
| `TierHTTPProxy`                | `Core`, `Production`                                      |
| `TierIPC`                      | `Core`, `Production`                                      |
| `TierLogger`                   | `Core`, `Production`                                      |
| `TierModuleCache`              | `Core`, `Production`                                      |
| `TierOpenExternal`             | `Core`, `Production`                                      |
| `TierRemoteProcedureCall`      | `Core`, `Production`                                      |
| `TierSchemeAssets`             | `Core`, `Production`                                      |
| `TierTelemetry`                | `Core`, `Production`                                      |
| `Trace`                        | `PostHog`, `Production.Diagnostics`, `Production.PostHog` |
| `Wire`                         | `Production.Extensions`                                   |

---

## How Build Variants Affect Each Element 🧩

- Not every Element needs to understand the full build matrix.
- Each Element only needs to know where it fits.

| Element    | Relevant Tier Flags                          | Build Impact                                                                                      |
| :--------- | :------------------------------------------- | :------------------------------------------------------------------------------------------------ |
| `Air`      | None directly                                | Reads `ProductVersion` for update checks                                                          |
| `Cocoon`   | `TierExtensionActivation`                    | Affects extension loading strategy                                                                |
| `Common`   | `TierRemoteProcedureCall`, `TierLogger`      | Defines transport and logging traits                                                              |
| `Echo`     | None directly                                | Fixed scheduler implementation                                                                    |
| `Grove`    | None directly                                | Future: inherits transport from `Common`                                                          |
| `Maintain` | `ProductQuality`, `ProductVersion`           | Build orchestration uses quality/version                                                          |
| `Mist`     | `NetworkMountainPort`                        | `DNS` server binds to configured port                                                             |
| `Mountain` | All `Tier*` flags                            | Gates feature implementations via `Cargo` features                                                |
| `Rest`     | None directly                                | Compiler is always active                                                                         |
| `SideCar`  | `Require` (`Node.js` version)                | Downloads correct `Node.js` binary                                                                |
| `Sky`      | `Pack`, `Boot`, `ProductQuality`             | Selects workbench variant at build time                                                           |
| `Vine`     | `NetworkMountainPort`, `NetworkCocoonPort`   | Port numbers baked into the `gRPC` stubs produced by `prost-build`                                |
| `Wind`     | `TierConfiguration`, `TierLogger`, `TierIPC` | Uses tiers for service layer behavior; `TierIPC` selects IPC routing in `TauriMainProcessService` |
| `Worker`   | None directly                                | Fixed service worker implementation                                                               |

---

## Related Documentation 📖

- [EnvironmentVariables.md](EnvironmentVariables.md) - full catalog of every
  `.env` variable.
- [TierGatedImplementationSelection.md](Workflow/TierGatedImplementationSelection.md) -
  cross-Element tier propagation workflow.

---

**Project Maintainers:** Source Open
([Source/Open@Editor.Land](mailto:Source/Open@Editor.Land)) |
[GitHub Repository](https://github.com/CodeEditorLand/Land) |
[Report an Issue](https://github.com/CodeEditorLand/Land/issues)
