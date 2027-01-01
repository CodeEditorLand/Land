# Build Matrix & Environment Variables

Every build configuration variant, environment variable, and how they propagate
across all Elements in the [`Land`][Land] 🏞️ monorepo.

[`Land`][Land] 🏞️ is a 17-Element repository: [`Air`][Air] 🪁,
[`Cache`][Cache] 📦, [`Cocoon`][Cocoon] 🦋, [`Common`][Common] 🧑🏻‍🏭,
[`Echo`][Echo] 📣, [`Exchange`][Exchange] 🔁, [`Grove`][Grove] 🌳,
[`Maintain`][Maintain] 💪🏻, [`Mist`][Mist] 🌫️, [`Mountain`][Mountain] ⛰️,
[`Rest`][Rest] ⛱️, [`SideCar`][SideCar] 🚃, [`Sky`][Sky] 🌌, [`Vine`][Vine] 🌿,
[`Water`][Water] 💧, [`Wind`][Wind] 🍃, and [`Worker`][Worker] 🍩. There is no
`Output` Element: [`Rest`][Rest] ⛱️ owns the compiled VS Code tree.
[`Cocoon`][Cocoon] 🦋 is the default single-process `Node.js` host of the
vanilla VS Code `extensionHostProcess.js`; [`Grove`][Grove] 🌳 is the
`Rust`/`WASM` extension host (`Wasmtime` sandbox); [`Wind`][Wind] 🍃 is the
`Electron`→`Tauri` compatibility layer; [`Water`][Water] 💧 is a retired
research archive excluded from the root Cargo workspace;
[`Maintain`][Maintain] 💪🏻 `Codegen Protocol`, `Codegen Surface` and
`Codegen LanguageFeatureSurface` emit
`Element/Mountain/Configuration/Generated/Surface/` and
`Element/Vine/Configuration/Generated/`, while `Codegen Reverse` and
`Codegen MainThreadProtocol` emit `Element/Cocoon/Source/Protocol/Generated/`.
Telemetry is `OTLP`-only and development opt-in. [`Vine`][Vine] 🌿 gRPC is
loopback + token + optional TLS. Builds are single-Variant:
`Maintain Build --Variant <name>` or `Maintain Build --Profile <name>`.

---

## Table of Contents 📑

1. [Build Variant Profiles](#build-variant-profiles)
2. [Environment Variables Reference](#environment-variables-reference)
3. [File Mapping](#file-mapping)
4. [How Build Variants Affect Each Element](#how-build-variants-affect-each-element)
5. [Related Documentation](#related-documentation)

---

## Build Variant Profiles 📦

[`Land`][Land] 🏞️ resolves a build through three layers:

- **Route presets** - owned by `Common::Domain::Route::Routes`
  (`Element/Common/Configuration/Source/Domain/Route/Routes.rs`: `Const`,
  `Named_Rows`, `Extra_Presets`, `Axes`, `PolicyKind`, `Find`/`Find_Named`/
  `Policy_Of`/`Shape_Of`/`Preset_Shape`/`All_Presets`/`Rows`/
  `Representative_Of`/`Validate`); each fixes the `Shell`, `Workbench`,
  `ExtensionHost`, `Transport` and `Compile` dimensions.
- **Profiles** - `Common::Domain::Route::Profiles::Const` (48 rows in
  `Profiles.rs`), each mapped onto one preset. Every route generates a base
  build and a separate `-reactor` variation. `Maintain Build --Profile <name>`
  selects one. `Element/Vine/Configuration/Source/Route/Table/Routes.rs` is a
  derived const-fn view, not a hand table. The generated
  [`Build Manual`][BuildManualDoc] lists every profile and its operating
  conditions.
- **Overlays** - the `.env.Land*` files loaded by
  `Substrate/Compositional/Source/Environment/Resolve/Resolve_Files.rs`. Flavor
  overlays are `RustOnly`, `NodeFirst`, `Full`, `Bundled` and `Reactor`
  (`Element/Maintain/Configuration/Source/Build/Resolution/Variant/Flavor/Flavors.rs`);
  `Maintain Build --Variant <name>` or `--Flavor <name>` selects them.

| Overlay            | File                                                              | Purpose                                                                                                                                                                                                                                                                                                            |
| ------------------ | ----------------------------------------------------------------- | ------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------ |
| Core               | `.env.Land` (fallback `.env.Land.Sample`)                         | Product identity, tier defaults, network ports, build switches                                                                                                                                                                                                                                                     |
| Production         | `.env.Land.Production` (template `.env.Land.Production.Sample`)   | Production product identity and tier overrides                                                                                                                                                                                                                                                                     |
| Node               | `.env.Land.Node` (fallback `.env.Land.Node.Sample`)               | `Pick`, `Require`                                                                                                                                                                                                                                                                                                  |
| Extensions         | `.env.Land.Extensions` (fallback `.env.Land.Extensions.Sample`)   | `Ship`, `Lodge`, `Extend`, `Probe`, `Skip`, `Mute`, `Wire`, `Install`                                                                                                                                                                                                                                              |
| Telemetry          | `.env.Land.Telemetry` (fallback `.env.Land.Telemetry.Sample`)     | `Pipe`, `Emit`, `Capture`, `Trace`, `Record`                                                                                                                                                                                                                                                                       |
| Diagnostics        | `.env.Land.Diagnostics` (fallback `.env.Land.Diagnostics.Sample`) | `Inspect`, `Watch`, `HotReload`, `LiveReloadPort`, `DebugServer`, `LandDevURL`, `Smoke`, `Trace`, `Record`, `Disable`, `DisableUIFixes`                                                                                                                                                                            |
| Bundled            | `.env.Land.Bundled` (fallback `.env.Land.Bundled.Sample`)         | `Pack`, `Boot`                                                                                                                                                                                                                                                                                                     |
| Shim               | `.env.Land.Shim` (fallback `.env.Land.Shim.Sample`)               | `TierShim`, tier overrides, `ProductFlavor`                                                                                                                                                                                                                                                                        |
| Flavors            | `.env.Land.RustOnly`, `.env.Land.NodeFirst`, `.env.Land.Full`     | Preset tier routing (`RustOnly` all [`Mountain`][Mountain] ⛰️, `NodeFirst` all Node, `Full` NodeDeferred IPC + [`Mist`][Mist] 🌫️ WebSocket)                                                                                                                                                                            |
| Reactor            | `.env.Land.Reactor`                                               | Each generated `<profile>-reactor` variation adds `ReactorBackend` and selects the `reactor` icon while its base profile stays unchanged; Rest-kind (`Browser`/`Node` shell) variations also add Rest's `RestReactorBuild` gate; explicit overlay for flavor composition; orthogonal to tier and packaging flavors |
| Production domains | `.env.Land.Production.<Domain>`                                   | Per-domain production overrides (`Node`, `Extensions`, `Telemetry`, `Diagnostics`, `Bundled`, `Shim`)                                                                                                                                                                                                              |

Local `.env.Land*` files are gitignored; the checked-in `.Sample` files are the
fallback when a local file is absent. Production files have no `.Sample`
fallback: copy the `.Sample` template to the production name to activate the
overlay. Each Element consumer reads from the same `.env.Land*` files, so a tier
flip is picked up by every Element through its own build system.

### Release Channels

Every generated build profile is also one durable GitHub release channel: **96**
channels for the 48 base profiles and their 48 `-reactor` variations, including
the debug/development and `bundler-preparation` profiles. The release tag is the
exact profile name and the title is `Land - <profile>`. The releases are
published with zero assets; built binaries and application assets are attached
later to the same release. No release is named after a date or version, and a
new build does not create a new release. Shell variants, flavor overlays, route
presets and generated `cargo land-<profile>` aliases select a build but are not
release channels. See [ReleaseChannels.md][ReleaseChannelsDoc].

| Element                   | Language         | Build System                                        | How It Reads Env Vars                                                                                                               |
| ------------------------- | ---------------- | --------------------------------------------------- | ----------------------------------------------------------------------------------------------------------------------------------- |
| [`Air`][Air] 🪁           | `Rust`           | `build.rs` + `Cargo`                                | Runtime `std::env::var` (`ProductVersion` for update checks, `LAND_UPDATE_PUBLIC_KEY`)                                              |
| [`Cache`][Cache] 📦       | `Rust`           | `build.rs` + `Cargo`                                | `rustc-env` + `--cfg` feature flags                                                                                                 |
| [`Cocoon`][Cocoon] 🦋     | `TypeScript`     | `Rest Compile` + `Rest Bundle`                      | `CocoonTierDefine` and `__LAND_DEFINES__` in `Element/Cocoon/Source/Configuration/BundlePlan.ts`; `process.env` at runtime          |
| [`Common`][Common] 🧑🏻‍🏭     | `Rust`           | `build.rs` + `Cargo`                                | `rustc-env` + `--cfg` feature flags; runtime `std::env::var`                                                                        |
| [`Echo`][Echo] 📣         | `Rust`           | `build.rs` + `Cargo`                                | `rustc-env` + `--cfg` feature flags                                                                                                 |
| [`Exchange`][Exchange] 🔁 | `Rust`           | `build.rs` + `Cargo`                                | Identity build: `rustc-env` `LAND_BUILD_IDENTITY`, no tier env                                                                      |
| [`Grove`][Grove] 🌳       | `Rust`           | `build.rs` + `Cargo`                                | `rustc-env` + `--cfg` feature flags                                                                                                 |
| [`Maintain`][Maintain] 💪🏻 | `Rust`           | `build.rs` + `Cargo`                                | Resolves `.env.Land*` at runtime through `CodegenProduct::Product::Environment`; `LAND_BUILD_IDENTITY`                              |
| [`Mist`][Mist] 🌫️         | `Rust`           | `build.rs` + `Cargo`                                | Runtime env (`MistDNS`, ports)                                                                                                      |
| [`Mountain`][Mountain] ⛰️ | `Rust`           | `Element/Mountain/Configuration/Build.rs` + `Cargo` | `LandPreset` at build; `Tier*`/`Product*` via the generated `LandFixTier` table and runtime env; `Network*` via `option_env!`       |
| [`Rest`][Rest] ⛱️         | `Rust`           | `build.rs` + `Cargo`                                | Runtime `Product`, `ProductFlavor`, `Clean`, `Disable`, `DisableUIFixes`, `SourceMaps`, `Minify`, `StripComments`, `Mangle`, `Lean` |
| [`SideCar`][SideCar] 🚃   | `Rust`           | `build.rs` + `Cargo`                                | Vendors `Node.js` distributions per target triple; `Maintain Build` stages `NODE_VERSION`                                           |
| [`Sky`][Sky] 🌌           | `TypeScript`     | `Astro` + `Vite`                                    | `ResolveDefines` / `__LAND_DEFINES__`; `Pack`, `Boot`, `LandRoute`, `Variant`                                                       |
| [`Vine`][Vine] 🌿         | `Proto` + `Rust` | `prost-build` + `Cargo`                             | Identity build; no port numbers are baked into the stubs                                                                            |
| [`Wind`][Wind] 🍃         | `TypeScript`     | `Rest Compile` + `tsc`                              | `__LAND_DEFINES__` and `import.meta.env` in `Element/Wind/Source/Utility/Tier.ts`                                                   |
| [`Worker`][Worker] 🍩     | `TypeScript`     | `Rest Compile`                                      | `__LAND_DEFINES__` (`__INCREMENT__`, `__DEV__`)                                                                                     |

### Environment Variable Propagation 📊

The `.env.Land*` files feed every Element through its build system:

```mermaid
graph TB
    Env[".env.Land* files"] --> Resolve["Compositional::Environment::Resolve"]
    Resolve --> Rust["Rust Elements<br/>build.rs + runtime env"]
    Resolve --> Rest["Rest Compile / Bundle<br/>__LAND_DEFINES__ + CocoonTierDefine"]
    Resolve --> Sky["Sky astro.config.ts<br/>ResolveDefines"]
    Rest --> Cocoon["Cocoon"]
    Rest --> Wind["Wind"]
    Rest --> Worker["Worker"]
    Resolve --> Mountain["Mountain"]
    Resolve --> Vine["Vine"]
```

- `Maintain Build` resolves the files through
  `CodegenProduct::Product::Environment`, which calls
  `Compositional::Environment::Resolve::Resolve_Map`. The resolver merges the
  root file, the production root, each domain overlay and its production
  sibling, then the accepted caller variables.
- `Tier*` values are compile-time `env!` constants (emitted by the build script
  from the `.env.Land*` files) with runtime `std::env::var` overrides. No
  `Tier*` value currently activates a `Cargo` feature:
  `Element/Maintain/CodegenTier/Source/Output/Tier/CargoFeatures.rs` is empty.
- `Rest Compile` and `Rest Bundle` consume the provider-owned defines in
  `Element/Common/Configuration/Source/Runtime/Build/Define/Table.rs`:
  `__DEV__`, `__INCREMENT__`, `__TRACK_DISPOSABLES__`,
  `import.meta.env.{Capture,Emit,Pipe,Trace,Render,Smoke,Disable,DisableUIFixes}`.
  [`Cocoon`][Cocoon] 🦋's `Element/Cocoon/Source/Configuration/BundlePlan.ts`
  merges `CocoonTierDefine`, `ResolveDefines`, and the [`Cocoon`][Cocoon] 🦋
  build/hosting/transport defines.
- [`Wind`][Wind] 🍃's `Element/Wind/Source/Utility/Tier.ts` resolves tiers from
  `globalThis.__LandTiers`, then `import.meta.env.Tier*`, then the hard-coded
  defaults.
- [`Sky`][Sky] 🌌's `Element/Sky/astro.config.ts` uses `ResolveDefines` from
  `Element/Wind/Source/Configuration/Defines.ts`.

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

| Variable                       | Default          | Description                                                                                                                                                                                                                                                                                                                                                                                                                                                 |
| :----------------------------- | :--------------- | :---------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- |
| `ProductApplicationName`       | `fiddee`         |                                                                                                                                                                                                                                                                                                                                                                                                                                                             |
| `ProductCommit`                | `dev`            |                                                                                                                                                                                                                                                                                                                                                                                                                                                             |
| `ProductDataFolderName`        | `.fiddee`        |                                                                                                                                                                                                                                                                                                                                                                                                                                                             |
| `ProductEmbedderIdentifier`    | `fiddee-desktop` |                                                                                                                                                                                                                                                                                                                                                                                                                                                             |
| `ProductFlavor`                | `IWTNMMMMMM`     | 10-char build flavor code appended to identifiers. Set `ProductFlavorLong=true` for human-readable names.                                                                                                                                                                                                                                                                                                                                                   |
| `ProductNameLong`              | `FIDDEE`         |                                                                                                                                                                                                                                                                                                                                                                                                                                                             |
| `ProductNameShort`             | `FIDDEE`         |                                                                                                                                                                                                                                                                                                                                                                                                                                                             |
| `ProductQuality`               | `development`    |                                                                                                                                                                                                                                                                                                                                                                                                                                                             |
| `ProductServerApplicationName` | `fiddee-server`  |                                                                                                                                                                                                                                                                                                                                                                                                                                                             |
| `ProductURLProtocol`           | `fiddee`         |                                                                                                                                                                                                                                                                                                                                                                                                                                                             |
| `ProductVersion`               | `1.118.0`        | [`Land`][Land] 🏞️ version and feature tier gate. Resolved from `.env.Land*` by `Maintain Codegen Product` / `Maintain Build` and emitted to `Element/Common/TypeScript/Generated/ProductIdentity.ts` and `Element/Sky/Public/product.json`; [`Mountain`][Mountain] ⛰️ and [`Cocoon`][Cocoon] 🦋 also read `Product*` at runtime. See [TierGatedImplementationSelection.md][TierGatedImplementationSelectionDoc] for the cross-Element propagation workflow. |

### Network 🌐

- Port bindings for [`Mountain`][Mountain] ⛰️ and [`Cocoon`][Cocoon] 🦋 `gRPC`
  servers.
- Override to run multiple concurrent sessions.

| Variable              | Default | Description                               |
| :-------------------- | :------ | :---------------------------------------- |
| `NetworkCocoonPort`   | `50052` | `gRPC` port for [`Cocoon`][Cocoon] 🦋     |
| `NetworkMountainPort` | `50051` | `gRPC` port for [`Mountain`][Mountain] ⛰️ |

[`Cocoon`][Cocoon] 🦋 reads `MOUNTAIN_GRPC_PORT` and `COCOON_GRPC_PORT` at
runtime; they default to `50051` and `50052`.

### Transport 🌐

Tier flags that gate how Elements communicate with each other.

| Variable                  | Default                   | Description                                                                                                                                                                                                                                                                                              |
| :------------------------ | :------------------------ | :------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- |
| `TierHTTPProxy`           | `HandRolled`              | HTTP proxy tier: `HandRolled` or `Hyper`                                                                                                                                                                                                                                                                 |
| `TierIPC`                 | [`Mountain`][Mountain] ⛰️ | IPC routing tier for [`Wind`][Wind] 🍃 `TauriMainProcessService`. [`Mountain`][Mountain] = all calls to native backend; `NodeDeferred` = [`Mountain`][Mountain] first, [`Cocoon`][Cocoon] 🦋 fallback on miss; `Node` = all calls to [`Cocoon`][Cocoon] `Node.js`. Runtime switch - no rebuild required. |
| `TierLogger`              | `Standard`                | Logger backend tier: `Standard` or `Ring`                                                                                                                                                                                                                                                                |
| `TierRemoteProcedureCall` | `gRPC`                    | Transport + communication: `gRPC` or `SharedMemory`                                                                                                                                                                                                                                                      |
| `TierSchemeAssets`        | `FileSystem`              | Asset scheme handler: `Embedded`, `Hybrid`, or `FileSystem`                                                                                                                                                                                                                                              |

### File System & Search 🧩

Tier flags controlling native file operations, search, and watchers.

| Variable          | Default      | Description                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                  |
| :---------------- | :----------- | :--------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- |
| `TierFileSystem`  | `Layer2`     | File system implementation: `Layer2`, `Layer3`, or `Layer4`                                                                                                                                                                                                                                                                                                                                                                                                                                                                  |
| `TierFileWatcher` | `Layer4`     | `Layer4` forwards `createFileSystemWatcher` to [`Mountain`][Mountain] ⛰️'s native `notify`-crate backend in `Element/Mountain/Configuration/Source/Environment/Workspace/FileWatcherProvider.rs` (`FSEvents` / `inotify` / `ReadDirectoryChangesW`, per-handle debounce, glob-to-regex filter). `Stub` drops every watch registration and blinds `TypeScript` / `ESLint` / `Tailwind` (and every other `LSP`-driven) extension to disk mutations. Keep `Layer4` as the default; flip to `Stub` only for isolation debugging. |
| `TierFindFiles`   | `Layer3`     | File search: `Layer3` or `Layer4`                                                                                                                                                                                                                                                                                                                                                                                                                                                                                            |
| `TierGlob`        | `JavaScript` | Glob matching: `JavaScript` or `Native`                                                                                                                                                                                                                                                                                                                                                                                                                                                                                      |

### `VS Code` API Surface 🔐

Tier flags gating `VS Code` API compatibility layers.

| Variable             | Default             | Description                                      |
| :------------------- | :------------------ | :----------------------------------------------- |
| `TierClipboard`      | `Layer3`            | Clipboard: `Layer3`, `Layer4`, `Layer5`          |
| `TierConfiguration`  | [`Cache`][Cache] 📦 | Configuration service: [`Cache`][Cache], `Eager` |
| `TierDiagnostics`    | `Full`              | Diagnostics propagation: `Full`, `Delta`         |
| `TierDocumentMirror` | `Full`              | Document mirror mode: `Full`, `Lazy`             |
| `TierOpenExternal`   | `Layer3`            | Open external links: `Layer3`, `Layer4`          |

### Lifecycle & Concurrency 🚀

Tier flags controlling extension activation strategy and module caching.

| Variable                  | Default      | Description                                                                            |
| :------------------------ | :----------- | :------------------------------------------------------------------------------------- |
| `TierExtensionActivation` | `Parallel8`  | Extension activation concurrency: `Sequential`, `Parallel4`, `Parallel8`, `Parallel16` |
| `TierExtensionScan`       | `Sequential` | Extension scan: `Sequential` or `Parallel`                                             |
| `TierModuleCache`         | `Simple`     | Module caching: `Simple`, `Off`, or `Shared`                                           |

### Telemetry 📈

Telemetry is `OTLP`-only and development opt-in. The compile-time keys live in
`.env.Land.Telemetry`; release builds compile telemetry out (Rust
`cfg!(debug_assertions)`, TypeScript `import.meta.env.DEV` /
`NODE_ENV !== "production"`).

| Variable        | Shipped value (`.env.Land.Telemetry.Sample`) | Provider fallback (`Common::Build::Define::Table`) | Description                                                                                                |
| :-------------- | :------------------------------------------- | :------------------------------------------------- | :--------------------------------------------------------------------------------------------------------- |
| `Pipe`          | `http://127.0.0.1:4318`                      | `http://127.0.0.1:4318`                            | `OTLP` HTTP collector endpoint                                                                             |
| `Emit`          | `false`                                      | `true`                                             | `OTLP` exporter toggle; `false`/`0`/`off` drops spans                                                      |
| `Capture`       | `false`                                      | `true`                                             | Master telemetry kill switch; `false`/`0`/`off` stops `OTLP` regardless of `Emit`                          |
| `Trace`         | _(empty)_                                    | `all`                                              | Span filter (comma-separated tags or `all`)                                                                |
| `Record`        | `0`                                          | `0`                                                | Persist [`Mountain`][Mountain] ⛰️'s dev log to `<app-data>/logs/<timestamp>/Mountain.dev.log`; `1` enables |
| `TierTelemetry` | `Synchronous`                                | -                                                  | Telemetry transport tier: `Synchronous`, `Batched`, `Off` (`.env.Land`)                                    |

The provider fallbacks apply only when a key is absent; the shipped
`.env.Land.Telemetry.Sample` sets `Emit=false` and `Capture=false`, so telemetry
is off until a developer opts in.

### Build-Shim 📦

Variables exported by build scripts (not stored in `.env` files).

| Variable        | Default                                                                         | Description                                                                                                                                                      |
| :-------------- | :------------------------------------------------------------------------------ | :--------------------------------------------------------------------------------------------------------------------------------------------------------------- |
| `BundleLevel`   | `debug`                                                                         | Passed to `Maintain Script Sign` to select the `Tauri` output directory (`Target/debug/` or `Target/release/`). Also sets the ad-hoc re-sign identity correctly. |
| `CopyToDesktop` | _(unset)_                                                                       | When set to any non-empty value, copies the signed `.app` to `~/Desktop` after signing. Convenience shortcut for quick `Finder` launch.                          |
| `MountainDir`   | `Element/Mountain`                                                              | Override the [`Mountain`][Mountain] ⛰️ element root. Used by `Maintain Script Sign` to locate `Entitlements.plist` and the `Tauri` bundle output directory.      |
| `Compiler`      | [`Rest`][Rest] ⛱️                                                               | Compiler label for the build pipeline; `Maintain Build` defaults it to [`Rest`][Rest] when no profile, template or `--Env Compiler=...` sets it.                 |
| `Bundle`        | `true`                                                                          | Build-driver flag that triggers bundling; set by `Featureless_Defaults` for route-only profiles.                                                                 |
| `Clean`         | `true`                                                                          | Build-driver flag that makes the tree a function of the current build.                                                                                           |
| `Compile`       | `true` (production) / `false` (debug)                                           | Build-driver flag that enables the compile step.                                                                                                                 |
| `NODE_ENV`      | `development` (debug) / `production` (production)                               | Selects development or production overlays and defines.                                                                                                          |
| `NODE_VERSION`  | `22`                                                                            | `Node.js` major staged from `Element/SideCar/<target-triple>/NODE/<version>/` into `Element/Mountain/Binary/node-<target-triple>`.                               |
| `RUST_LOG`      | `info` / `warn`                                                                 | `Rust` log level from the `.vscode/land-config.json` profiles (`info` for `production`, `warn` for `release` and `web-browser`).                                 |
| `NODE_OPTIONS`  | `--max-old-space-size=8192` (production) / `--max-old-space-size=16384` (debug) | V8 heap-size option from the `.vscode/land-config.json` profiles.                                                                                                |

> - `Maintain Build` does not call `Maintain Script Sign`; signing, notarization
>   and the updater manifest are separate `Maintain Script` operations.
> - `Maintain Script Sign` re-signs the `.app` bundle with `xattr -cr` +
>   `codesign` and applies `Element/Mountain/Entitlements.plist`.
> - `BundleLevel=debug Element/Maintain/Target/release/Maintain Script Sign`
>   runs the macOS signing step by hand.
> - Signing is also verified by the export pipeline's `package` and `verify`
>   hooks when the matching `binary` block in `.vscode/land-config.json` is
>   non-empty.

### Subsystem Routing Tiers 🧩

Per-subsystem routing tiers from `.env.Land.Sample`. Each value names where the
dispatch arms for that IPC subsystem run. The full variable catalog is in
[EnvironmentVariables.md][EnvironmentVariablesDoc].

| Variable                    | Default                   | Source file        |
| :-------------------------- | :------------------------ | :----------------- |
| `TierTerminal`              | [`Mountain`][Mountain] ⛰️ | `.env.Land.Sample` |
| `TierSCM`                   | [`Mountain`][Mountain] ⛰️ | `.env.Land.Sample` |
| `TierDebug`                 | [`Mountain`][Mountain] ⛰️ | `.env.Land.Sample` |
| `TierLanguageFeatures`      | [`Mountain`][Mountain] ⛰️ | `.env.Land.Sample` |
| `TierSearch`                | [`Mountain`][Mountain] ⛰️ | `.env.Land.Sample` |
| `TierOutputChannel`         | [`Mountain`][Mountain] ⛰️ | `.env.Land.Sample` |
| `TierNativeHost`            | [`Mountain`][Mountain] ⛰️ | `.env.Land.Sample` |
| `TierTreeView`              | [`Mountain`][Mountain] ⛰️ | `.env.Land.Sample` |
| `TierStorage`               | [`Mountain`][Mountain] ⛰️ | `.env.Land.Sample` |
| `TierModel`                 | [`Mountain`][Mountain] ⛰️ | `.env.Land.Sample` |
| `TierTasks`                 | `Node`                    | `.env.Land.Sample` |
| `TierAuth`                  | [`Mountain`][Mountain] ⛰️ | `.env.Land.Sample` |
| `TierEncryption`            | [`Mountain`][Mountain] ⛰️ | `.env.Land.Sample` |
| `TierExtensionHost`         | `Process`                 | `.env.Land.Sample` |
| `TierWebSocket`             | `Disabled`                | `.env.Land.Sample` |
| `TierCommandEventBroadcast` | `Off`                     | `.env.Land.Sample` |
| `MistDNS`                   | `Disabled`                | `.env.Land.Sample` |

---

## File Mapping 🗺️

Which `.env.Land*` file each variable originates from:

- `Core` = `.env.Land.Sample` (`.env.Land` local override)
- `Production` = `.env.Land.Production` (template `.env.Land.Production.Sample`)
- `Bundled` = `.env.Land.Bundled.Sample` (`.env.Land.Bundled` local override)
- `Extensions` = `.env.Land.Extensions.Sample` (`.env.Land.Extensions` local
  override)
- `Node` = `.env.Land.Node.Sample` (`.env.Land.Node` local override)
- `Telemetry` = `.env.Land.Telemetry.Sample` (`.env.Land.Telemetry` local
  override)
- `Diagnostics` = `.env.Land.Diagnostics.Sample` (`.env.Land.Diagnostics` local
  override)
- `Shim` = `.env.Land.Shim.Sample` (`.env.Land.Shim` local override)
- `Production.*` tokens map to the corresponding `.env.Land.Production.*` files.
- `BundleLevel`, `CopyToDesktop`, `MountainDir`, `Compiler`, `Bundle`, `Clean`,
  `Compile`, `NODE_ENV`, `NODE_VERSION`, `RUST_LOG` and `NODE_OPTIONS` are
  exported by the build driver / `.vscode/land-config.json` profiles; full
  details are in [EnvironmentVariables.md][EnvironmentVariablesDoc].
- The subsystem `Tier*` variables listed under Subsystem Routing Tiers originate
  from `Core` (`.env.Land.Sample`).

| Variable                    | Files                                                                                |
| :-------------------------- | :----------------------------------------------------------------------------------- |
| `AgentClaude`               | `Core` (commented)                                                                   |
| `AgentCopilot`              | `Core` (commented)                                                                   |
| `AgentMCP`                  | `Core` (commented)                                                                   |
| `Boot`                      | `Bundled`, `Production.Bundled`                                                      |
| `Bundle`                    | `Build-Shim`                                                                         |
| `BundleLevel`               | `Build-Shim` (exported by the build)                                                 |
| `Capture`                   | `Telemetry`, `Production.Telemetry`                                                  |
| `Clean`                     | `Build-Shim`                                                                         |
| `Compile`                   | `Build-Shim`                                                                         |
| `CopyToDesktop`             | `Build-Shim`                                                                         |
| `DebugServer`               | `Diagnostics`, `Production.Diagnostics`                                              |
| `Dependency`                | `.vscode/land-config.json` profiles                                                  |
| `Disable`                   | `Core`, `Production`, `Diagnostics`, `Production.Diagnostics`                        |
| `DisableUIFixes`            | `Core`, `Diagnostics`                                                                |
| `Emit`                      | `Telemetry`, `Production.Telemetry`                                                  |
| `Extend`                    | `Extensions`, `Production.Extensions`                                                |
| `HotReload`                 | `Diagnostics`, `Production.Diagnostics`                                              |
| `Inspect`                   | `Diagnostics`, `Production.Diagnostics`                                              |
| `Install`                   | `Extensions`, `Production.Extensions`                                                |
| `LandDevURL`                | `Diagnostics`                                                                        |
| `LiveReloadPort`            | `Diagnostics`, `Production.Diagnostics`                                              |
| `Lodge`                     | `Extensions`, `Production.Extensions`                                                |
| `MistDNS`                   | `Core`                                                                               |
| `MountainDir`               | `Build-Shim` (exported by the build)                                                 |
| `Mute`                      | `Extensions`, `Production.Extensions`                                                |
| `NODE_ENV`                  | `Build-Shim` / `.vscode/land-config.json` profiles                                   |
| `NODE_OPTIONS`              | `.vscode/land-config.json` profiles                                                  |
| `NODE_VERSION`              | `Build-Shim` / `.vscode/land-config.json` profiles                                   |
| `NetworkCocoonPort`         | `Core`, `Production`                                                                 |
| `NetworkMountainPort`       | `Core`, `Production`                                                                 |
| `Pack`                      | `Bundled`, `Production.Bundled`                                                      |
| `Pick`                      | `Node`, `Production.Node`                                                            |
| `Pipe`                      | `Telemetry`, `Production.Telemetry`                                                  |
| `Probe`                     | `Extensions`, `Production.Extensions`                                                |
| `Product*`                  | `Core`, `Production`; `ProductFlavor` also `Shim`, `Production.Shim`, flavors        |
| `Record`                    | `Telemetry`, `Production.Telemetry`, `Diagnostics`, `Production.Diagnostics`         |
| `Require`                   | `Node`, `Production.Node`                                                            |
| `RUST_LOG`                  | `.vscode/land-config.json` profiles                                                  |
| `Ship`                      | `Extensions`, `Production.Extensions`                                                |
| `Skip`                      | `Extensions`, `Production.Extensions`                                                |
| `Smoke`                     | `Diagnostics`, `Production.Diagnostics`                                              |
| `Tier*`                     | `Core`, `Production`; flavors `RustOnly`, `NodeFirst`, `Full`; `Shim` for `TierShim` |
| `TierCommandEventBroadcast` | `Core`, `Production`                                                                 |
| `TierShim`                  | `Shim`, `Production.Shim`, `RustOnly`, `NodeFirst`, `Full`                           |
| `Trace`                     | `Telemetry`, `Production.Telemetry`, `Diagnostics`, `Production.Diagnostics`         |
| `Watch`                     | `Diagnostics`, `Production.Diagnostics`                                              |
| `Wire`                      | `Extensions`, `Production.Extensions`                                                |

---

## How Build Variants Affect Each Element 🧩

- Not every Element needs to understand the full build matrix.
- Each Element only needs to know where it fits.

| Element                   | Relevant Tier Flags                                             | Build Impact                                                                                      |
| :------------------------ | :-------------------------------------------------------------- | :------------------------------------------------------------------------------------------------ |
| [`Air`][Air] 🪁           | None directly                                                   | Reads `ProductVersion` for update checks; verifies updates with `LAND_UPDATE_PUBLIC_KEY`          |
| [`Cache`][Cache] 📦       | `TierConfiguration`, `TierFileSystem`                           | Process-wide caching primitives; tiers select behavior at runtime                                 |
| [`Cocoon`][Cocoon] 🦋     | `TierExtensionActivation`, `TierExtensionHost`, `TierWebSocket` | Affects extension loading and hosting strategy                                                    |
| [`Common`][Common] 🧑🏻‍🏭     | `TierRemoteProcedureCall`, `TierLogger`                         | Defines transport and logging traits                                                              |
| [`Echo`][Echo] 📣         | None directly                                                   | Fixed scheduler implementation                                                                    |
| [`Exchange`][Exchange] 🔁 | None directly                                                   | Export plane; identity build only                                                                 |
| [`Grove`][Grove] 🌳       | `TierExtensionHost`                                             | `Rust`/`WASM` extension host (`Wasmtime` sandbox)                                                 |
| [`Maintain`][Maintain] 💪🏻 | `ProductQuality`, `ProductVersion`                              | Build orchestration uses quality/version; resolves `.env.Land*`                                   |
| [`Mist`][Mist] 🌫️         | `MistDNS`, `NetworkMountainPort`                                | `DNS` server opt-in (`MistDNS`) and port selection                                                |
| [`Mountain`][Mountain] ⛰️ | All `Tier*` flags                                               | Compile-time `env!` constants plus runtime overrides; route selected by `LandPreset`              |
| [`Rest`][Rest] ⛱️         | `TierFileSystem`, `TierFileWatcher`                             | Compiler and output-transform engine; `Product`, `Disable`, `DisableUIFixes`, `SourceMaps` gates  |
| [`SideCar`][SideCar] 🚃   | `Require`, `NODE_VERSION`                                       | Vendors `Node.js` distributions per target triple and major                                       |
| [`Sky`][Sky] 🌌           | `Pack`, `Boot`, `ProductQuality`                                | Selects workbench variant and bundled layout at build time                                        |
| [`Vine`][Vine] 🌿         | `NetworkMountainPort`, `NetworkCocoonPort`                      | `gRPC` protocol and loopback + token + optional TLS; no baked ports                               |
| [`Wind`][Wind] 🍃         | `TierConfiguration`, `TierLogger`, `TierIPC`                    | Uses tiers for service layer behavior; `TierIPC` selects IPC routing in `TauriMainProcessService` |
| [`Worker`][Worker] 🍩     | None directly                                                   | Service worker compiled by `Rest Compile`                                                         |

---

## Related Documentation 📖

- [EnvironmentVariables.md][EnvironmentVariablesDoc] - full catalog of every
  `.env` variable.
- [TierGatedImplementationSelection.md][TierGatedImplementationSelectionDoc] -
  cross-Element tier propagation workflow.
- [Building.md][BuildingDoc] - build entry points and profile usage.
- [BuildPipeline.md][BuildPipelineDoc] - build stages and artifact layout.
- [ReleaseChannels.md][ReleaseChannelsDoc] - GitHub release channels, tags and
  asset attachment.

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
[BuildManualDoc]:
	https://github.com/CodeEditorLand/Land/blob/Current/Documentation/Manual/README.md
[BuildPipelineDoc]:
	https://github.com/CodeEditorLand/Land/blob/Current/Documentation/GitHub/BuildPipeline.md
[BuildingDoc]:
	https://github.com/CodeEditorLand/Land/blob/Current/Documentation/GitHub/Building.md
[EnvironmentVariablesDoc]:
	https://github.com/CodeEditorLand/Land/blob/Current/Documentation/GitHub/EnvironmentVariables.md
[ReleaseChannelsDoc]:
	https://github.com/CodeEditorLand/Land/blob/Current/Documentation/GitHub/ReleaseChannels.md
[TierGatedImplementationSelectionDoc]:
	https://github.com/CodeEditorLand/Land/blob/Current/Documentation/GitHub/Workflow/TierGatedImplementationSelection.md
